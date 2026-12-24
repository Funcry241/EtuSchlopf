// Read the same timed score as the stem owner. XML position identifies a
// carrier only; a backup moves the musical clock, never a staff's clef.
use super::*;

struct Event<'a, 'input> {
    note: Node<'a, 'input>,
    staff: usize,
    voice: &'a str,
    start: i64,
    end: i64,
    rest: bool,
}

fn events<'a, 'input>(measure: Node<'a, 'input>) -> Option<Vec<Event<'a, 'input>>> {
    let mut at = 0;
    let mut anchor = None;
    let mut out = Vec::new();
    for node in measure.children().filter(Node::is_element) {
        match node.tag_name().name() {
            "backup" | "forward" => {
                at = rhythmic_cursor(node, at)?;
                anchor = None;
            }
            "note" => {
                let staff = staff_of(node)?;
                let voice = field(node, "voice").unwrap_or("1");
                let rest = child(node, "rest").is_some();
                let start = if child(node, "chord").is_some() {
                    let (t, lane, label) = anchor?;
                    if rest || staff != lane || voice != label { return None }
                    t
                } else {
                    anchor = (!rest).then_some((at, staff, voice));
                    at
                };
                at = rhythmic_cursor(node, at)?;
                let end = start.checked_add(rhythmic_duration(node)?)?;
                out.push(Event { note: node, staff, voice, start, end, rest });
            }
            "attributes" if !out.is_empty() && child(node, "divisions").is_some() => return None,
            _ => {}
        }
    }
    Some(out)
}

pub(crate) fn timed_rest_clefs(xml: &str) -> BTreeMap<usize, &'static str> {
    let mut signs = BTreeMap::new();
    let Ok(doc) = Document::parse(xml) else { return signs };
    for part in doc.root_element().children().filter(|n| n.has_tag_name("part")) {
        let mut context = PrintContext::default();
        for bar in part.children().filter(|n| n.has_tag_name("measure")) {
            let print = context.for_measure(bar);
            let Some(rows) = events(bar) else { continue };
            for row in rows.iter().filter(|r| r.rest && r.start < r.end) {
                let Some(staff) = &print[row.staff] else { continue };
                let Some((_, Some(clef))) = staff.clefs.range(..=row.start).next_back() else { continue };
                let sign = match clef {
                    PianoClef::TrebleG2 => "G",
                    PianoClef::BassF4 => "F",
                };
                signs.insert(row.note.range().start, sign);
            }
        }
    }
    signs
}

// Both voices have the same ordering at every overlap. Include the
// contiguous approach and continuation up to explicit rests. No partial
// beam, open tie, voice crossing, unison or competing stem decision.
fn opposed_runs(
    rows: &[Event<'_, '_>],
    groups: &[Group<'_>],
    staff: usize,
    occupied: &[StemEdit],
) -> Option<Vec<StemEdit>> {
    let local = rows.iter().filter(|r| r.staff == staff);
    let voices = local.clone().filter(|r| !r.rest).map(|r| r.voice).collect::<BTreeSet<_>>();
    if voices.len() != 2 || local.clone().any(|r| r.start >= r.end
        || r.note.attribute("print-object") == Some("no") || !voices.contains(r.voice))
    {
        return None;
    }
    let lane = groups.iter().filter(|g| g.staff() == staff);
    let attacks = lane.clone().flat_map(|g| &g.attacks).collect::<Vec<_>>();
    let mut upper = None;
    let mut selected = BTreeSet::new();
    for (i, &a) in attacks.iter().enumerate() {
        for (j, &b) in attacks.iter().enumerate().skip(i + 1) {
            if !overlap(a, b) { continue }
            if a.voice == b.voice || a.clef.is_none() || a.clef != b.clef { return None }
            let over = if entirely_above(a, b) { a.voice }
                else if entirely_above(b, a) { b.voice } else { return None };
            if upper.replace(over).is_some_and(|prior| prior != over) { return None }
            selected.extend([i, j]);
        }
    }
    let top = upper?;
    let mut edits = Vec::new();
    for voice in voices {
        let mut line = attacks.iter().copied().enumerate()
            .filter(|(_, a)| a.voice == voice).collect::<Vec<_>>();
        line.sort_unstable_by_key(|(_, a)| a.start);
        for run in line.chunk_by(|(_, a), (_, b)| a.end == b.start) {
            if !run.iter().any(|(i, _)| selected.contains(i)) { continue }
            let start = run.first()?.1.start;
            let end = run.last()?.1.end;
            let rests = local.clone().filter(|r| r.voice == voice && r.rest);
            let explicit = rests.clone().any(|r| r.end == start) && rests.clone().any(|r| r.start == end);
            let isolated = line.len() == 1 && rests.clone().next().is_none()
                && run[0].1.heads.first()?.ties?.sides == TieSides::default()
                && start > 0 && local.clone().any(|r| r.end > end);
            if !(explicit || isolated)
                || rests.clone().any(|r| r.start < end && start < r.end)
                || lane.clone().filter(|g| g.voice() == voice && g.attacks.iter()
                    .any(|a| a.start < end && start < a.end)).any(|g| !g.writable())
            {
                return None;
            }
            let direction = if voice == top { Direction::Up } else { Direction::Down };
            let mut link = None;
            for &(_, attack) in run {
                let [head] = attack.heads.as_slice() else { return None };
                let (from, to, stem) = head.stem?;
                let ties = head.ties?;
                let key = (head.written_pitch?, ties.alteration);
                if attack.has_chord_members || attack.clef != run[0].1.clef
                    || stem != direction.opposite().xml()
                    || occupied.iter().any(|&(a, b, _)| a < to && from < b)
                    || link != ties.sides.stop.map(|number| (number, key))
                {
                    return None;
                }
                link = ties.sides.start.map(|number| (number, key));
                edits.push((from, to, direction.xml()));
            }
            if link.is_some() { return None }
        }
    }
    Some(edits)
}

pub(super) fn bounded_directions(
    measure: Node<'_, '_>,
    groups: &[Group<'_>],
    occupied: &[StemEdit],
) -> Vec<StemEdit> {
    let Some(rows) = events(measure) else { return Vec::new() };
    (0..2).filter_map(|staff| opposed_runs(&rows, groups, staff, occupied)).flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: &str = "<attributes><clef><sign>G</sign><line>2</line></clef></attributes>";
    const F: &str = "<attributes><clef><sign>F</sign><line>4</line></clef></attributes>";
    const GAP: &str = "<note><rest/><duration>1</duration><voice>5</voice></note>";

    fn score(bars: &str) -> String {
        format!("<score-partwise><part id=\"P\">{bars}</part></score-partwise>")
    }

    #[test]
    fn backup_uses_the_clef_at_the_rest_onset_and_carries_the_last_change() {
        let xml = score(&format!("<measure>{G}<forward><duration>1</duration></forward>{F}
            <backup><duration>1</duration></backup>{GAP}{GAP}</measure><measure>{GAP}</measure>"));
        assert_eq!(timed_rest_clefs(&xml).into_values().collect::<Vec<_>>(), ["G", "F", "F"]);
    }

    #[test]
    fn a_later_serialized_clef_can_precede_the_rest_and_another_staff_cannot_move_it() {
        let xml = score(&format!("<measure>{G}<forward><duration>1</duration></forward>{GAP}
            <backup><duration>1</duration></backup>{F}
            <attributes><clef number=\"2\"><sign>G</sign><line>2</line></clef></attributes>
            </measure>"));
        assert_eq!(timed_rest_clefs(&xml).into_values().collect::<Vec<_>>(), ["F"]);
    }

    #[test]
    fn conflicting_signs_and_invalid_backup_give_no_new_anchor() {
        for signs in [format!("{G}{F}"), format!("{G}<backup><duration>1</duration></backup>")] {
            assert!(timed_rest_clefs(&score(&format!("<measure>{signs}{GAP}</measure>"))).is_empty());
        }
    }

    fn passage(bottom: &str) -> String {
        let rest = GAP.replace(">5<", ">8<");
        format!("<measure>{G}{GAP}
            <note><pitch><step>A</step><octave>4</octave></pitch><duration>1</duration><tie type=\"start\"/><voice>5</voice><type>quarter</type><stem>down</stem></note>
            <note><pitch><step>A</step><octave>4</octave></pitch><duration>1</duration><tie type=\"stop\"/><voice>5</voice><type>quarter</type><stem>down</stem></note>
            {GAP}<backup><duration>4</duration></backup>{rest}{rest}
            <note><pitch><step>{bottom}</step><octave>4</octave></pitch><duration>1</duration><voice>8</voice><type>quarter</type><stem>up</stem></note>{rest}</measure>")
    }

    fn plan(bars: &str) -> Vec<StemEdit> {
        plan_stem_directions(&score(bars), false, |_, m, g, _| bounded_directions(m, g, &[]))
    }

    #[test]
    fn tied_run_turns_as_one_and_repeats_independently() {
        let bar = passage("E");
        for copies in [1, 2] {
            let directions = plan(&bar.repeat(copies)).into_iter().map(|x| x.2).collect::<Vec<_>>();
            assert_eq!(directions, [Direction::Up.xml(), Direction::Up.xml(), Direction::Down.xml()].repeat(copies));
        }
    }

    #[test]
    fn unison_open_tie_and_mixed_existing_direction_remain_untouched() {
        assert!(plan(&passage("A")).is_empty());
        assert!(plan(&passage("E").replace("<tie type=\"stop\"/>", "")).is_empty());
        assert!(plan(&passage("E").replacen(">down<", ">up<", 1)).is_empty());
    }
}
