// Typed metric-beam observation only: no candidate write, filesystem sink, or report projection.

#[derive(Debug, Clone)]
struct PartialBeatMeasureSpan {
    start: usize,
    end: usize,
}

#[derive(Debug, Clone)]
struct PartialBeatRawNote {
    start: usize,
    end: usize,
    text: String,
}

#[derive(Debug, Clone)]
struct PartialBeatNoteInfo {
    index: usize,
    cursor_run: Option<usize>,
    start: i64,
    duration: i64,
    staff: String,
    voice: String,
    note_type: String,
    is_rest: bool,
    is_chord: bool,
    is_hidden: bool,
    existing_beams: usize,
}

fn partial_beat_measure_spans(xml: &str) -> Vec<PartialBeatMeasureSpan> {
    let mut spans = Vec::new();
    let mut scan = 0_usize;
    while let Some(rel_start) = xml[scan..].find("<measure") {
        let start = scan + rel_start;
        let Some(open_end_rel) = xml[start..].find('>') else { break; };
        let content_start = start + open_end_rel + 1;
        let Some(close_rel) = xml[content_start..].find("</measure>") else { break; };
        let end = content_start + close_rel + "</measure>".len();
        spans.push(PartialBeatMeasureSpan { start, end });
        scan = end;
    }
    spans
}

fn partial_beat_raw_notes(text: &str) -> Vec<PartialBeatRawNote> {
    let mut notes = Vec::new();
    let mut scan = 0_usize;
    while let Some(rel_start) = text[scan..].find("<note") {
        let start = scan + rel_start;
        let Some(open_end_rel) = text[start..].find('>') else { break; };
        let start_tag = &text[start..start + open_end_rel + 1];
        if start_tag.ends_with("/>") {
            let end = start + open_end_rel + 1;
            notes.push(PartialBeatRawNote { start, end, text: text[start..end].to_string() });
            scan = end;
            continue;
        }
        let content_start = start + open_end_rel + 1;
        let Some(close_rel) = text[content_start..].find("</note>") else { break; };
        let end = content_start + close_rel + "</note>".len();
        notes.push(PartialBeatRawNote { start, end, text: text[start..end].to_string() });
        scan = end;
    }
    notes
}

fn partial_beat_note_infos(measure_text: &str, raw_notes: &[PartialBeatRawNote]) -> Vec<PartialBeatNoteInfo> {
    let mut infos = Vec::new();
    let mut cursor = 0_i64;
    let mut cursor_run = Some(0_usize);
    let mut last_non_chord_start = 0_i64;
    let mut note_pos = 0_usize;
    let mut scan = 0_usize;
    loop {
        let next_note = measure_text[scan..].find("<note").map(|p| scan + p);
        let next_backup = measure_text[scan..].find("<backup").map(|p| scan + p);
        let next_forward = measure_text[scan..].find("<forward").map(|p| scan + p);
        let mut candidates = Vec::new();
        if let Some(p) = next_note { candidates.push((p, "note")); }
        if let Some(p) = next_backup { candidates.push((p, "backup")); }
        if let Some(p) = next_forward { candidates.push((p, "forward")); }
        candidates.sort_by_key(|(p, _)| *p);
        let Some((pos, kind)) = candidates.first().copied() else { break; };
        match kind {
            "backup" => {
                let Some(end) = measure_text[pos..].find("</backup>").map(|e| pos + e + "</backup>".len()) else { break; };
                let rewind = partial_beat_first_i64(&measure_text[pos..end], "duration").unwrap_or(0);
                cursor_run = cursor_run.and_then(|run| {
                    (rewind > 0 && rewind == cursor).then_some(run + 1)
                });
                cursor -= rewind.max(0);
                scan = end;
            }
            "forward" => {
                let Some(end) = measure_text[pos..].find("</forward>").map(|e| pos + e + "</forward>".len()) else { break; };
                cursor += partial_beat_first_i64(&measure_text[pos..end], "duration").unwrap_or(0).max(0);
                scan = end;
            }
            "note" => {
                let Some(raw) = raw_notes.get(note_pos) else { break; };
                note_pos += 1;
                let duration = partial_beat_first_i64(&raw.text, "duration").unwrap_or(0).max(0);
                let is_chord = raw.text.contains("<chord") || raw.text.contains("<chord/");
                let is_rest = raw.text.contains("<rest") || raw.text.contains("<rest/");
                let is_hidden = raw.text.contains("print-object=\"no\"");
                let start = if is_chord { last_non_chord_start } else { cursor };
                let staff = partial_beat_first_text(&raw.text, "staff").unwrap_or_else(|| "1".to_string());
                let voice = partial_beat_first_text(&raw.text, "voice").unwrap_or_else(|| "1".to_string());
                let note_type = partial_beat_first_text(&raw.text, "type").unwrap_or_default();
                let existing_beams = raw.text.match_indices("<beam").count();
                infos.push(PartialBeatNoteInfo {
                    index: raw.start,
                    cursor_run,
                    start,
                    duration,
                    staff,
                    voice,
                    note_type,
                    is_rest,
                    is_chord,
                    is_hidden,
                    existing_beams,
                });
                if !is_chord {
                    last_non_chord_start = start;
                    cursor += duration;
                }
                scan = raw.end;
            }
            _ => break,
        }
    }
    infos
}

fn partial_beat_level(info: &PartialBeatNoteInfo) -> usize {
    match info.note_type.as_str() {
        "eighth" => 1,
        "16th" => 2,
        "32nd" => 3,
        "64th" => 4,
        _ => 0,
    }
}

fn partial_beat_is_beam_candidate(info: &PartialBeatNoteInfo) -> bool {
    !info.is_rest
        && !info.is_hidden
        && !info.is_chord
        && info.duration > 0
        && matches!(info.note_type.as_str(), "eighth" | "16th" | "32nd" | "64th")
}

fn partial_beat_first_i64(text: &str, tag: &str) -> Option<i64> {
    partial_beat_first_text(text, tag).and_then(|value| value.trim().parse::<i64>().ok())
}

fn partial_beat_first_text(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&close)? + start;
    Some(text[start..end].trim().to_string())
}

fn partial_beat_measure_number(measure_text: &str) -> Option<String> {
    let marker = "<measure";
    let start = measure_text.find(marker)?;
    let open_end = measure_text[start..].find('>')? + start;
    let open = &measure_text[start..open_end];
    let key = "number=\"";
    let key_start = open.find(key)? + key.len();
    let key_end = open[key_start..].find('\"')? + key_start;
    Some(open[key_start..key_end].to_string())
}

/// Observe clef positions in the same measure cursor used for the beam attacks.
fn metric_beam_clef_boundaries(measure: &str) -> Option<BTreeMap<String, Vec<i64>>> {
    let mut boundaries = BTreeMap::new();
    if !measure.contains("<clef") {
        return Some(boundaries);
    }
    let document = roxmltree::Document::parse(measure).ok()?;
    let mut cursor = 0_i64;
    let mut indications = BTreeMap::new();
    for node in document.root_element().children().filter(roxmltree::Node::is_element) {
        let duration = || {
            node.children()
                .find(|child| child.has_tag_name("duration"))
                .and_then(|child| child.text())
                .and_then(|text| text.trim().parse::<i64>().ok())
                .unwrap_or(0)
                .max(0)
        };
        match node.tag_name().name() {
            "backup" => cursor = cursor.checked_sub(duration())?,
            "forward" => cursor = cursor.checked_add(duration())?,
            "note" if !node.children().any(|child| child.has_tag_name("chord")) => {
                cursor = cursor.checked_add(duration())?;
            }
            "attributes" => {
                for clef in node.children().filter(|child| child.has_tag_name("clef")) {
                    let staff = clef.attribute("number").unwrap_or("1");
                    let field = |name| {
                        clef.children()
                            .find(|child| child.has_tag_name(name))
                            .and_then(|child| child.text())
                            .map(str::trim)
                    };
                    indications.insert((staff, cursor), (
                        field("sign")?,
                        field("line").and_then(|text| text.parse::<i64>().ok()),
                        field("clef-octave-change").and_then(|text| text.parse::<i64>().ok()).unwrap_or(0),
                        clef.attribute("print-object") != Some("no"),
                    ));
                }
            }
            _ => {}
        }
    }
    let mut previous = BTreeMap::new();
    for ((staff, at), (sign, line, octave, visible)) in indications {
        let state = (sign, line, octave);
        if previous.insert(staff, state) != Some(state) && visible && at > 0 {
            boundaries.entry(staff.to_owned()).or_insert_with(Vec::new).push(at);
        }
    }
    Some(boundaries)
}

// The beam planner needs evidence of a complete silent gap. A rest in a
// different cursor pass cannot establish silence over a sounding head on
// the same staff and voice. For a long gap, a fresh outgoing tie at the
// far end does not witness a continuation of the earlier stem. A tie
// arriving at the first note alone does not disqualify an isolated pair.
// Only the view for optional grouping is restricted. All actual rests,
// XML byte offsets and the original note map stay with their owners.
fn metric_beam_support<'a>(
    infos: &'a [PartialBeatNoteInfo],
    raw: &[PartialBeatRawNote],
) -> std::borrow::Cow<'a, [PartialBeatNoteInfo]> {
    use std::borrow::Cow;
    let mut excluded = Vec::new();
    for rest in infos.iter().filter(|n| n.is_rest && !n.is_hidden && !n.is_chord && n.duration > 0) {
        let lane = || infos.iter().filter(|n| {
            !n.is_rest && n.duration > 0 && n.staff == rest.staff && n.voice == rest.voice
        });
        if lane().any(|n| !n.is_chord && n.start < rest.start + rest.duration
            && n.start + n.duration > rest.start)
        {
            excluded.push(rest.index);
            continue;
        }
        let Some(left) = lane().filter(|n| partial_beat_is_beam_candidate(n)
            && n.start + n.duration == rest.start).max_by_key(|n| (n.start, n.index)) else {
            continue;
        };
        let Some(right) = lane().filter(|n| partial_beat_is_beam_candidate(n)
            && n.start >= rest.start + rest.duration).min_by_key(|n| (n.start, n.index)) else {
            continue;
        };
        if right.start - rest.start < left.duration + right.duration {
            continue;
        }
        if lane().filter(|n| n.start == right.start).any(|n| {
            let Some(note) = raw.iter().find(|r| r.start == n.index) else { return true; };
            roxmltree::Document::parse(&note.text).map_or(true, |document| {
                document.descendants().any(|link| {
                    (link.has_tag_name("tie") || link.has_tag_name("tied"))
                        && matches!(link.attribute("type"), Some("start" | "continue"))
                })
            })
        }) {
            excluded.push(rest.index);
        }
    }
    if excluded.is_empty() {
        Cow::Borrowed(infos)
    } else {
        Cow::Owned(infos.iter().filter(|n| !excluded.contains(&n.index)).cloned().collect())
    }
}

#[cfg(test)]
mod optional_rest_support_tests {
    use super::{metric_beam_support,partial_beat_note_infos,partial_beat_raw_notes};

    fn fixture(unit: i64, gap: i64, first: &str, last: &str, extra: &str) -> String {
        let note = |item: &str, d, kind, marks| format!(
            "<note>{item}<duration>{d}</duration><voice>2</voice><type>{kind}</type><staff>2</staff>{marks}</note>"
        );
        let head = "<pitch><step>D</step><octave>4</octave></pitch>";
        let a = note(head,unit,"16th",first);
        let b = note("<rest/>",gap,"eighth","");
        let c = note(head,unit,"16th",last);
        format!("<measure>{a}{b}{c}{extra}</measure>")
    }

    fn accepts(xml: &str) -> bool {
        let raw = partial_beat_raw_notes(xml);
        let infos = partial_beat_note_infos(xml,&raw);
        let proof = metric_beam_support(&infos, &raw);
        let sounding = |v: &[super::PartialBeatNoteInfo]| v.iter().filter(|n| !n.is_rest)
            .map(|n| (n.index,n.start,n.duration)).collect::<Vec<_>>();
        assert_eq!(sounding(&infos),sounding(&proof));
        assert_eq!(infos.iter().filter(|n| n.is_rest).count(),1);
        proof.iter().any(|n| n.is_rest)
    }

    #[test]
    fn approaching_and_outgoing_ties_have_distinct_gap_evidence() {
        for unit in [12,24,60] {
            let start = r#"<tie type="start"/>"#;
            let stop = r#"<tie type="stop"/>"#;
            assert!(accepts(&fixture(unit,2*unit,stop,"","")));
            assert!(accepts(&fixture(unit,2*unit,"",stop,"")));
            assert!(accepts(&fixture(unit,unit,"",start,"")));
            assert!(!accepts(&fixture(unit,2*unit,stop,start,"")));
            assert!(!accepts(&fixture(unit,2*unit,"",start,"")));
        }
    }

    #[test]
    fn outgoing_chord_link_requires_the_same_voice() {
        let member = r#"<note><chord/><pitch><step>G</step><octave>4</octave></pitch><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff><notations><tied type="start"/></notations></note>"#;
        assert!(!accepts(&fixture(24,48,"","",member)));
        assert!(accepts(&fixture(24,48,"","",&member.replace("<voice>2","<voice>3"))));
    }

    #[test]
    fn a_parallel_sounding_head_defeats_only_its_own_silent_gap() {
        let overlap = "<backup><duration>72</duration></backup><note><pitch><step>E</step><octave>4</octave></pitch><duration>48</duration><voice>2</voice><type>eighth</type><staff>2</staff></note>";
        assert!(!accepts(&fixture(24,48,"","",overlap)));
        assert!(accepts(&fixture(24,48,"","",&overlap.replace("<staff>2","<staff>1"))));
    }

    #[test]
    fn a_comment_or_let_ring_is_not_an_outgoing_tie() {
        let marks = r#"<!-- <tie type="start"/> --><notations><tied type="let-ring"/></notations>"#;
        assert!(accepts(&fixture(24,48,"",marks,"")));
    }
}
