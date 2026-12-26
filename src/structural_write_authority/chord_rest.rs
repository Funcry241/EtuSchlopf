//! A written rest joining two attacks belongs to the serialized line.
//! Account for the entire left attack, including its physical chord members.
use super::{FinalChordEncodingNote as Note, final_chord_note_fragment_is_visible as visible};
use std::collections::BTreeSet;

pub(super) fn retain(
    xml: &str,
    notes: &[Note],
    channel: impl Fn(&str) -> Option<usize>,
    starts: &mut BTreeSet<usize>,
) {
    let shown = |n: &Note| n.duration > 0 && xml.get(n.range.clone()).is_some_and(visible);
    let mut retained = Vec::new();
    for (i, rest) in notes.iter().enumerate() {
        if !rest.rest_like || rest.chord_member || !shown(rest) || i < 2 {
            continue;
        }
        let left = &notes[i - 1];
        let Some(right) = notes.get(i + 1) else {
            continue;
        };
        let Some(lane) = channel(rest.voice.trim()) else {
            continue;
        };
        if !left.chord_member
            || right.chord_member
            || left.onset.checked_add(left.duration) != Some(rest.onset)
            || rest.onset.checked_add(rest.duration) != Some(right.onset)
        {
            continue;
        }
        let Some(root) = notes[..i].iter().rposition(|n| !n.chord_member) else {
            continue;
        };
        let owns = |n: &Note| {
            shown(n)
                && !n.rest_like
                && n.pitch_midi.is_some()
                && n.staff == rest.staff
                && channel(n.voice.trim()) == Some(lane)
        };
        if !owns(right)
            || !notes[root..i].iter().all(|n| {
                owns(n)
                    && n.onset == left.onset
                    && n.duration == left.duration
                    && n.voice == left.voice
            })
            || !notes[root..=i + 1].windows(2).all(|p| {
                xml.get(p[0].range.end..p[1].range.start)
                    .is_some_and(|s| !s.contains("<backup") && !s.contains("<forward"))
            })
        {
            continue;
        }
        // A connected beam already owns the passage. Inserting a
        // physical rest there can turn two flags into a printed beam.
        // Leave that decision to the established beam and rest owners.
        // A beam never serves as evidence of elapsed or sounding time.
        if joined(
            xml.get(notes[root].range.clone()),
            xml.get(right.range.clone()),
        ) {
            continue;
        }
        let others = notes.iter().filter(|n| {
            shown(n) && n.staff == rest.staff && channel(n.voice.trim()).is_some_and(|c| c != lane)
        });
        // A witness must survive even if every other candidate leaves.
        // Count only pre-existing source duties or a rest with strictly
        // less overlapping sound than the removal threshold. Never feed
        // this pass's own decisions back into its inputs.
        let spans = others
            .filter(|n| {
                n.pitch_midi.is_some()
                    || n.rest_like
                        && !n.chord_member
                        && (starts.contains(&n.range.start) || below_threshold(n, notes, shown))
            })
            .filter_map(|n| Some((n.onset, n.onset.checked_add(n.duration)?)));
        if !covered(rest.onset, right.onset, spans) {
            retained.push(rest.range.start);
        }
    }
    retained.extend(entries(xml, notes, &channel));
    starts.extend(retained);
}

/// A line which enters inside the first beat of a bar shows the short rest
/// before it, as it does inside the bar. While no other line of the staff
/// begins with it, that rest is the only witness of the entry. The print
/// plan decides later, on the complete derivation, whether it stays visible.
fn entries(xml: &str, notes: &[Note], channel: impl Fn(&str) -> Option<usize>) -> Vec<usize> {
    let part = |n: &Note| xml.get(n.range.clone()).unwrap_or_default();
    let shown = |n: &Note| n.duration > 0 && visible(part(n));
    // The rests are split at the beats. A value below a quarter which opens
    // the bar therefore stays inside the first beat.
    let short = |n: &Note| {
        ["eighth", "16th", "32nd", "64th"]
            .iter()
            .any(|t| part(n).contains(&format!("<type>{t}</type>")))
    };
    notes
        .windows(2)
        .filter(|w| {
            let (rest, head) = (&w[0], &w[1]);
            let lane = channel(head.voice.trim());
            rest.rest_like
                && rest.onset == 0
                && short(rest)
                && !head.rest_like
                && !rest.chord_member
                && !head.chord_member
                && shown(rest)
                && shown(head)
                && lane.is_some()
                && rest.staff == head.staff
                && rest.voice == head.voice
                && rest.duration == head.onset
                && xml
                    .get(rest.range.end..head.range.start)
                    .is_some_and(|s| !s.contains("<backup") && !s.contains("<forward"))
                && !notes.iter().any(|o| {
                    shown(o)
                        && o.pitch_midi.is_some()
                        && o.staff == head.staff
                        && o.onset == head.onset
                        && channel(o.voice.trim()) != lane
                        && !o.tie_stop
                })
        })
        .map(|w| w[0].range.start)
        .collect()
}

fn joined(left: Option<&str>, right: Option<&str>) -> bool {
    fn carries(fragment: &str, edge: &str) -> bool {
        let Ok(d) = roxmltree::Document::parse(fragment) else {
            return false;
        };
        let mut primary = d
            .root_element()
            .children()
            .filter(|n| n.has_tag_name("beam") && n.attribute("number").unwrap_or("1") == "1");
        let Some(beam) = primary.next() else {
            return false;
        };
        primary.next().is_none()
            && beam
                .text()
                .is_some_and(|s| matches!(s.trim(), "continue") || s.trim() == edge)
    }
    left.is_some_and(|n| carries(n, "begin")) && right.is_some_and(|n| carries(n, "end"))
}

fn below_threshold(n: &Note, notes: &[Note], shown: impl Fn(&Note) -> bool) -> bool {
    let Some(end) = n.onset.checked_add(n.duration) else {
        return false;
    };
    let mut pieces: Vec<_> = notes
        .iter()
        .filter(|p| p.staff == n.staff && p.pitch_midi.is_some() && shown(p))
        .map(|p| {
            (
                p.onset.max(n.onset),
                end.min(p.onset.saturating_add(p.duration)),
            )
        })
        .collect();
    pieces.sort_unstable();
    let mut cursor = n.onset;
    let mut length = 0;
    for (a, b) in pieces {
        let start = cursor.max(a);
        if b > start {
            length += b - start;
            cursor = b;
        }
    }
    length.saturating_mul(2) < n.duration
}

fn covered(mut cursor: i64, end: i64, spans: impl Iterator<Item = (i64, i64)>) -> bool {
    let mut spans: Vec<_> = spans.collect();
    spans.sort_unstable();
    for (a, b) in spans {
        if a > cursor {
            break;
        }
        cursor = cursor.max(b);
    }
    cursor >= end
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_continuous_primary_binds_the_passage() {
        let start = Some("<note><beam number='1'>begin</beam></note>");
        let stop = Some("<note><beam>end</beam></note>");
        let middle = Some("<note><beam>continue</beam></note>");
        assert!(joined(start, stop) && joined(middle, middle));
        assert!(!joined(stop, start) && !joined(start, None));
        for other in [
            "<note><beam number='2'>end</beam></note>",
            "<note><beam>end</beam><beam>end</beam></note>",
            "<note><beam>backward hook</beam></note>",
        ] {
            assert!(!joined(start, Some(other)));
        }
    }

    fn sample(scale: i64, label: usize) -> Vec<Note> {
        [
            (0, 2, false, false, 0),
            (0, 2, true, false, 0),
            (2, 2, false, true, 0),
            (4, 2, false, false, 0),
            (0, 3, false, true, 1),
            (3, 1, false, false, 1),
        ]
        .iter()
        .enumerate()
        .map(|(i, &(t, d, ch, rest, other))| Note {
            range: i * 20..i * 20 + 5,
            measure: 1,
            raw_note_index: i,
            onset: t * scale,
            duration: d * scale,
            chord_member: ch,
            rest_like: rest,
            pitch_identity: String::new(),
            pitch_midi: (!rest).then_some(60 + i as i32),
            voice: (label + other).to_string(),
            staff: "1".into(),
            tie_start: false,
            tie_stop: false,
            anchor_index: None,
            orphan_after_forward: false,
            source_event_id: None,
            attack_id: None,
            fragment_id: None,
        })
        .collect()
    }
    fn check(notes: &[Note], separator: &str, prior: bool) -> bool {
        let mut carrier = " ".repeat(128);
        carrier.replace_range(26..26 + separator.len(), separator);
        let mut found = BTreeSet::new();
        if prior {
            found.insert(notes[4].range.start);
        }
        retain(&carrier, notes, |v| v.parse().ok(), &mut found);
        found.contains(&notes[2].range.start)
    }
    #[test]
    fn simultaneous_retirements_do_not_cover_each_other() {
        for (scale, label) in [(1, 3), (7, 8), (10, 22)] {
            let mut notes = sample(scale, label);
            assert!(check(&notes, "", false));
            assert!(!check(&notes, "", true));
            notes[4].pitch_midi = Some(57);
            notes[4].rest_like = false;
            assert!(!check(&notes, "", false));
            notes[4].staff = "2".into();
            assert!(check(&notes, "", false));
        }
    }
    #[test]
    fn neither_changed_flanks_nor_cursor_breaks_are_proof() {
        let notes = sample(1, 1);
        for s in ["<backup/>", "<forward/>"] {
            assert!(!check(&notes, s, false));
        }
        for i in [0, 1, 3] {
            let mut alternate = notes.clone();
            alternate[i].voice = "2".into();
            assert!(!check(&alternate, "", false));
        }
        let mut altered = notes;
        altered[1].duration += 1;
        assert!(!check(&altered, "", false));
    }
    #[test]
    fn union_accepts_touching_but_not_overlapping_shortcuts() {
        assert!(covered(1, 7, [(3, 9), (0, 3), (2, 3)].into_iter()));
        assert!(!covered(1, 7, [(4, 9), (0, 3), (1, 3)].into_iter()));
    }
    #[test]
    fn only_an_unwitnessed_entry_inside_the_first_beat_keeps_its_rest() {
        // A rest, its entry, and a held note of another line.
        let found = |kind: &str, gap: &str, change: &dyn Fn(&mut [Note])| {
            let rest = format!("<note><rest/><type>{kind}</type></note>");
            let head = "<note><pitch/></note>";
            let xml = format!("{rest}{gap}{head}{head}");
            let mut notes = sample(1, 1);
            notes.truncate(3);
            let at = rest.len() + gap.len();
            let ranges = [0..rest.len(), at..at + head.len(), at + head.len()..xml.len()];
            for (n, range) in notes.iter_mut().zip(ranges) {
                (n.range, n.chord_member, n.duration) = (range, false, 1);
            }
            (notes[0].rest_like, notes[0].pitch_midi) = (true, None);
            (notes[1].onset, notes[1].rest_like, notes[1].pitch_midi) = (1, false, Some(60));
            (notes[2].onset, notes[2].rest_like, notes[2].pitch_midi) = (0, false, Some(48));
            notes[2].voice = "2".into();
            change(&mut notes);
            entries(&xml, &notes, |v| v.parse().ok())
        };
        let keep: &dyn Fn(&mut [Note]) = &|_| ();
        assert_eq!(found("16th", "", keep), [0]);
        assert!(found("quarter", "", keep).is_empty());
        assert!(found("16th", "<backup/>", keep).is_empty());
        assert!(found("16th", "", &|n| n[1].voice = "2".into()).is_empty());
        // Another line attacks together with the entry. A tied note does not.
        assert!(found("16th", "", &|n| n[2].onset = 1).is_empty());
        assert_eq!(found("16th", "", &|n| (n[2].onset, n[2].tie_stop) = (1, true)), [0]);
    }
}
