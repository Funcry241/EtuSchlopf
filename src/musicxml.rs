// v0.10.726 real crate-root module split from the old score grouping.
// No behavior change: original module body, visibility and call paths are preserved.

    use crate::model::{Event, EventKind, ExpectedDuration, Measure, Part, Pitch, Score};
    use anyhow::{anyhow, Context};
    use roxmltree::{Document, Node};
    use std::collections::BTreeMap;
    
    // Layout needs byte offsets in the original spelling, including quoted '>'.
    pub(crate) fn layout_open_end(fragment: &str) -> Option<usize> {
        let mut quote = None;
        for (i, byte) in fragment.bytes().enumerate() {
            match quote {
                Some(q) if byte == q => quote = None,
                None if matches!(byte, b'"' | b'\'') => quote = Some(byte),
                None if byte == b'>' => return Some(i),
                _ => {}
            }
        }
        None
    }

    // Consume whole attributes. Text and qualified names are not layout directives.
    pub(crate) fn layout_attribute<'a>(
        tag: &'a str,
        key: &str,
    ) -> Option<(std::ops::Range<usize>, &'a str)> {
        let mut rest = tag.strip_prefix("<measure").or_else(|| tag.strip_prefix("<print"))?;
        while rest.starts_with([' ', '\t', '\r', '\n']) {
            let start = tag.len() - rest.len();
            let (name, rhs) = rest.split_once('=')?;
            let quoted = rhs.trim_ascii_start();
            let quote = quoted.chars().next().filter(|q| matches!(q, '"' | '\''))?;
            let (value, tail) = quoted[1..].split_once(quote)?;
            if name.trim_ascii() == key {
                return Some((start..tag.len() - tail.len(), value));
            }
            rest = tail;
        }
        None
    }

    pub(crate) fn is_print_start(text: &str) -> bool {
        text.strip_prefix("<print")
            .is_some_and(|tail| tail.starts_with([' ', '\t', '\r', '\n', '/', '>']))
    }

    // Layout boundaries must be actual markup, not quoted examples in XML sections.
    pub(crate) fn layout_marker(body: &str, matches: impl Fn(&str) -> bool) -> anyhow::Result<Option<usize>> {
        let mut rest = body;
        while let Some(at) = rest.find('<') {
            rest = &rest[at..];
            if matches(rest) {
                return Ok(Some(body.len() - rest.len()));
            }
            let delimiter = if rest.starts_with("<!--") {
                "-->"
            } else if rest.starts_with("<![CDATA[") {
                "]]>"
            } else if rest.starts_with("<?") {
                "?>"
            } else {
                rest = &rest[1..];
                continue;
            };
            rest = rest.split_once(delimiter)
                .ok_or_else(|| anyhow::anyhow!("unclosed XML section in layout"))?.1;
        }
        Ok(None)
    }

    // Work on original byte ranges. A literal print example is not an instruction.
    pub(crate) fn next_print_tag(body: &str) -> anyhow::Result<Option<std::ops::Range<usize>>> {
        let Some(start) = layout_marker(body, is_print_start)? else {
            return Ok(None);
        };
        let end = layout_open_end(&body[start..])
            .ok_or_else(|| anyhow::anyhow!("horizontal-layout print opening tag is not closed"))?;
        Ok(Some(start..start + end + 1))
    }

    pub fn parse_musicxml(xml: &str) -> anyhow::Result<Score> {
        let sanitized_xml = strip_doctype(xml);
        let doc = Document::parse(&sanitized_xml).context("XML ist nicht wohlgeformt")?;
        let root = doc.root_element();
    
        if !is_el(root, "score-partwise") && !is_el(root, "score-timewise") {
            return Err(anyhow!(
                "Erwartet score-partwise oder score-timewise, gefunden: {}",
                root.tag_name().name()
            ));
        }
    
        if is_el(root, "score-timewise") {
            return Err(anyhow!(
                "score-timewise wird in dieser MVP-Version noch nicht unterstützt; bitte als score-partwise exportieren"
            ));
        }
    
        let title = first_descendant_text(root, "movement-title")
            .or_else(|| first_descendant_text(root, "work-title"));
        let part_names = parse_part_names(root);
        let mut parts = Vec::new();
    
        for part_node in root.children().filter(|n| is_el(*n, "part")) {
            parts.push(parse_part(part_node, &part_names)?);
        }
    
        if parts.is_empty() {
            return Err(anyhow!("Keine <part>-Elemente im MusicXML gefunden"));
        }
    
        Ok(Score { title, parts })
    }
    
    fn parse_part_names(root: Node<'_, '_>) -> BTreeMap<String, String> {
        let mut names = BTreeMap::new();
        for score_part in root.descendants().filter(|n| is_el(*n, "score-part")) {
            if let Some(id) = score_part.attribute("id") {
                let name = child_text(score_part, "part-name").unwrap_or_else(|| id.to_string());
                names.insert(id.to_string(), normalize_ws(&name));
            }
        }
        names
    }
    
    fn parse_part(part_node: Node<'_, '_>, part_names: &BTreeMap<String, String>) -> anyhow::Result<Part> {
        let id = part_node.attribute("id").unwrap_or("P?").to_string();
        let name = part_names.get(&id).cloned().unwrap_or_else(|| id.clone());
    
        let mut divisions = 1_i64;
        let mut beats = 4_i64;
        let mut beat_type = 4_i64;
        let mut measures = Vec::new();
    
        for (idx, measure_node) in part_node
            .children()
            .filter(|n| is_el(*n, "measure"))
            .enumerate()
        {
            let parsed = parse_measure(
                measure_node,
                idx + 1,
                divisions,
                beats,
                beat_type,
            )?;
            divisions = parsed.divisions;
            beats = parsed.beats;
            beat_type = parsed.beat_type;
            measures.push(parsed);
        }
    
        Ok(Part { id, name, measures })
    }
    
    pub(crate) fn implicit_measure_extent(
        xml: &str,
        divisions: i64,
        beats: i64,
        beat_type: i64,
    ) -> Option<i64> {
        let opening_tag = xml.split_once('>')?.0;
        if !opening_tag.contains("implicit") {
            return None;
        }
        let doc = Document::parse(xml).ok()?;
        implicit_measure_node_extent(doc.root_element(), divisions, beats, beat_type)
    }

    pub(crate) fn implicit_measure_node_extent(
        node: Node<'_, '_>,
        divisions: i64,
        beats: i64,
        beat_type: i64,
    ) -> Option<i64> {
        if node.attribute("implicit") != Some("yes") {
            return None;
        }
        let measure = parse_measure(node, 1, divisions, beats, beat_type).ok()?;
        let nominal = ExpectedDuration::new(measure.divisions, measure.beats, measure.beat_type);
        let extent = measure.expected.numerator;
        (measure.expected.denominator == 1 && nominal.compare_to_actual(extent) < 0).then_some(extent)
    }

    /// Only the note itself can suppress its printing. Child attributes,
    /// comments and notehead shape are independent of this decision.
    pub(crate) fn explicitly_hidden_note(block: &str) -> bool {
        block.contains("print-object")
            && Document::parse(block).is_ok_and(|document| {
                let note = document.root_element();
                is_el(note, "note") && note.attribute("print-object") == Some("no")
            })
    }

    /// Check the entire proposed cursor path against the *input* measure.
    /// A new rest must never enlarge its own allowance in an implicit measure.
    pub(crate) fn measure_fits_input_extent(
        xml: &str,
        divisions: i64,
        beats: i64,
        beat_type: i64,
        limit: i64,
    ) -> bool {
        let Ok(document) = Document::parse(xml) else { return false; };
        let node = document.root_element();
        if limit <= 0 || !is_el(node, "measure") {
            return false;
        }
        let Ok(bar) = parse_measure(node, 1, divisions, beats, beat_type) else {
            return false;
        };
        // Chord members do not advance the MusicXML cursor.
        bar.cursor_min >= 0
            && bar.cursor_max <= limit
            && bar.events.iter().all(|event| {
                event.start >= 0
                    && event.duration >= 0
                    && event.start.checked_add(event.duration).is_some_and(|end| end <= limit)
            })
    }

    pub(crate) fn parse_measure(
        measure_node: Node<'_, '_>,
        fallback_number: usize,
        inherited_divisions: i64,
        inherited_beats: i64,
        inherited_beat_type: i64,
    ) -> anyhow::Result<Measure> {
        let number = measure_node
            .attribute("number")
            .map_or_else(|| fallback_number.to_string(), ToOwned::to_owned);
    
        let mut divisions = inherited_divisions;
        let mut beats = inherited_beats;
        let mut beat_type = inherited_beat_type;
        let mut cursor = 0_i64;
        let mut cursor_min = 0_i64;
        let mut cursor_max = 0_i64;
        let mut last_non_chord_start = 0_i64;
        let mut events: Vec<Event> = Vec::new();
        let mut chord_head = None::<usize>;
        let mut covered_cross_staff_chord_members = Vec::new();
    
        for child in measure_node.children().filter(|n| n.is_element()) {
            if is_el(child, "attributes") {
                chord_head = None;
                if let Some(d) = child_text(child, "divisions").and_then(|s| parse_i64(&s)) {
                    divisions = d.max(1);
                }
                if let Some(time) = child.children().find(|n| is_el(*n, "time")) {
                    if let Some(b) = child_text(time, "beats").and_then(|s| parse_i64(&s)) {
                        beats = b.max(1);
                    }
                    if let Some(bt) = child_text(time, "beat-type").and_then(|s| parse_i64(&s)) {
                        beat_type = bt.max(1);
                    }
                }
            } else if is_el(child, "backup") {
                chord_head = None;
                let duration = child_text(child, "duration")
                    .and_then(|s| parse_i64(&s))
                    .unwrap_or(0)
                    .max(0);
                cursor -= duration;
                cursor_min = cursor_min.min(cursor);
                cursor_max = cursor_max.max(cursor);
            } else if is_el(child, "forward") {
                chord_head = None;
                let duration = child_text(child, "duration")
                    .and_then(|s| parse_i64(&s))
                    .unwrap_or(0)
                    .max(0);
                cursor += duration;
                cursor_min = cursor_min.min(cursor);
                cursor_max = cursor_max.max(cursor);
            } else if is_el(child, "note") {
                let duration = child_text(child, "duration")
                    .and_then(|s| parse_i64(&s))
                    .unwrap_or(0)
                    .max(0);
                let is_chord = child.children().any(|n| is_el(n, "chord"));
                let is_rest = child.children().any(|n| is_el(n, "rest"));
                let voice = child_text(child, "voice")
                    .map(|s| normalize_ws(&s))
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "1".to_string());
                let staff = child_text(child, "staff")
                    .map(|s| normalize_ws(&s))
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "1".to_string());
                let start = if is_chord { last_non_chord_start } else { cursor };
                let kind = if is_rest { EventKind::Rest } else { EventKind::Note };
                let pitch = if is_rest { None } else { parse_pitch(child) };
    
                let tie_stop = child.descendants().any(|node| {
                    (is_el(node, "tie") || is_el(node, "tied"))
                        && node.attribute("type") == Some("stop")
                });
                let visible = child.attribute("print-object") != Some("no");
                let note_type = child_text(child, "type")
                    .map(|s| normalize_ws(&s))
                    .filter(|s| !s.is_empty());
                let dots = child.children().filter(|n| is_el(*n, "dot")).count();
                if is_chord && pitch.is_some() && duration > 0
                    && let Some(head) = chord_head.map(|index| &events[index])
                    && head.pitch.is_some() && head.voice == voice && head.staff != staff
                    && head.start == start && head.duration >= duration
                {
                    covered_cross_staff_chord_members.push(events.len());
                }
                if !is_chord {
                    chord_head = Some(events.len());
                }

                events.push(Event {
                    kind,
                    staff,
                    voice,
                    start,
                    duration,
                    pitch,
                    is_chord,
                    tie_stop,
                    visible,
                    note_type,
                    dots,
                });
    
                if !is_chord {
                    last_non_chord_start = start;
                    cursor += duration;
                    cursor_min = cursor_min.min(cursor);
                    cursor_max = cursor_max.max(cursor);
                }
            }
        }
    
        let nominal = ExpectedDuration::new(divisions, beats, beat_type);
        let expected = if measure_node.attribute("implicit") == Some("yes") {
            let extent = events.iter().map(|event| event.start.saturating_add(event.duration))
                .fold(cursor_max, i64::max);
            if extent > 0 && nominal.compare_to_actual(extent) < 0 {
                ExpectedDuration { numerator: extent, denominator: 1 }
            } else {
                nominal
            }
        } else {
            nominal
        };
        Ok(Measure {
            number,
            divisions,
            beats,
            beat_type,
            expected,
            cursor_min,
            cursor_max,
            events,
            covered_cross_staff_chord_members,
        })
    }
    
    fn parse_pitch(note: Node<'_, '_>) -> Option<Pitch> {
        let pitch_node = note.children().find(|n| is_el(*n, "pitch"))?;
        let step = child_text(pitch_node, "step").map(|s| normalize_ws(&s))?;
        let alter = child_text(pitch_node, "alter")
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(0);
        let octave = child_text(pitch_node, "octave")
            .and_then(|s| s.trim().parse::<i32>().ok())?;
        Some(Pitch::new(step, alter, octave))
    }
    
    fn child_text(node: Node<'_, '_>, tag: &str) -> Option<String> {
        node.children()
            .find(|n| is_el(*n, tag))
            .and_then(|n| n.text())
            .map(ToOwned::to_owned)
    }
    
    fn first_descendant_text(node: Node<'_, '_>, tag: &str) -> Option<String> {
        node.descendants()
            .find(|n| is_el(*n, tag))
            .and_then(|n| n.text())
            .map(normalize_ws)
            .filter(|s| !s.is_empty())
    }
    
    
    fn strip_doctype(xml: &str) -> String {
        let mut cleaned = String::with_capacity(xml.len());
        let mut cursor = 0usize;
    
        while let Some(relative_start) = xml[cursor..].find("<!DOCTYPE") {
            let start = cursor + relative_start;
            cleaned.push_str(&xml[cursor..start]);
            let rest = &xml[start..];
            let Some(end_rel) = find_doctype_end(rest) else {
                return cleaned;
            };
            cursor = start + end_rel;
        }
        cleaned.push_str(&xml[cursor..]);
        cleaned
    }
    
    fn find_doctype_end(text: &str) -> Option<usize> {
        let bytes = text.as_bytes();
        let mut in_quote: Option<u8> = None;
        let mut internal_subset_depth = 0_i32;
    
        for (idx, &byte) in bytes.iter().enumerate() {
            match in_quote {
                Some(q) if byte == q => in_quote = None,
                Some(_) => {}
                None if byte == b'\'' || byte == b'\"' => in_quote = Some(byte),
                None if byte == b'[' => internal_subset_depth += 1,
                None if byte == b']' && internal_subset_depth > 0 => internal_subset_depth -= 1,
                None if byte == b'>' && internal_subset_depth == 0 => return Some(idx + 1),
                None => {}
            }
        }
    
        None
    }
    
    fn parse_i64(s: &str) -> Option<i64> {
        s.trim().parse::<i64>().ok()
    }
    
    fn normalize_ws(s: &str) -> String {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }
    
    fn is_el(node: Node<'_, '_>, name: &str) -> bool {
        node.is_element() && node.tag_name().name() == name
    }

#[cfg(test)]
mod doctype_readback_tests {
    use super::strip_doctype;

    #[test]
    fn strip_doctype_keeps_xml_without_declaration_unchanged() {
        let xml = "<score-partwise><part-list/></score-partwise>";
        assert_eq!(strip_doctype(xml), xml);
    }

    #[test]
    fn strip_doctype_removes_simple_and_multiple_declarations_without_other_changes() {
        let xml = "before<!DOCTYPE score-partwise SYSTEM 'one.dtd'>middle<!DOCTYPE score-partwise SYSTEM 'two.dtd'>after";
        assert_eq!(strip_doctype(xml), "beforemiddleafter");
    }

    #[test]
    fn strip_doctype_respects_internal_subset_and_quotes() {
        let xml = r#"a<!DOCTYPE score-partwise [<!ENTITY x ">">]><score-partwise>&x;</score-partwise>"#;
        assert_eq!(strip_doctype(xml), "a<score-partwise>&x;</score-partwise>");
    }

    #[test]
    fn strip_doctype_malformed_declaration_preserves_old_fail_closed_truncation() {
        let xml = "prefix<!DOCTYPE score-partwise [suffix";
        assert_eq!(strip_doctype(xml), "prefix");
    }
    #[test]
    fn parse_musicxml_transports_tie_stop_as_continuity_state() {
        let xml = "<score-partwise version=\"4.0\">\n  <part-list><score-part id=\"P1\"><part-name>Piano</part-name></score-part></part-list>\n  <part id=\"P1\"><measure number=\"\
1\">\n    <attributes><divisions>48</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>\n    <note><pitch><step>G</step><alter>1</alter><octave>2</octave></pitch><duration>48</duration><tie type=\"stop\"/><voice>2</voice><staff>2</staff></note>\n    <note><pitch><step>G</step><alter>1</alter><octave>4</octave></pitch><duration>48</duration><tie type=\"start\"/><voice>2</voice><staff>2</staff></note>\n  </measure></part>\n</score-partwise>";
        let score = super::parse_musicxml(xml).expect("fixture must parse");
        let events = &score.parts[0].measures[0].events;
        assert!(events[0].tie_stop);
        assert!(!events[1].tie_stop);
    }

}

