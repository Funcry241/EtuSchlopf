use super::{
    Direction, Group, PianoClef, PrintContext, StemEdit, TieSides, beam_groups, collect_attacks,
    compare_groups, isolated_direction, visible_voice_counts,
};
use roxmltree::Document;
use std::collections::BTreeMap;
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Observation,
    Production,
}

struct Unit<'a> {
    direction: Option<Direction>,
    edits: Vec<StemEdit>,
    neighbors: Vec<usize>,
    bar_start: usize,
    plain_context: Option<(usize, &'a str, PianoClef)>,
}

fn proposals_for_unit<'a>(
    group: &Group<'a>,
    isolated: bool,
    memberships: &BTreeMap<(usize, usize), Vec<usize>>,
    bar_start: usize,
) -> Unit<'a> {
    let covers_ties = group.attacks.iter().flat_map(|attack| &attack.heads).all(|head| {
        let occurrence_count = memberships.get(&head.source).map_or(0, Vec::len);
        head.ordinary_stem && head.ties.is_some_and(|ties| {
            usize::from(ties.sides != TieSides::default()) == occurrence_count
        })
    });
    let direction = if isolated && covers_ties && group.writable() {
        isolated_direction(group)
    } else {
        None
    };
    let mut edits = Vec::new();
    if let Some(direction) = direction {
        for (start, end, existing) in group.attacks.iter().flat_map(|attack| &attack.heads)
            .filter_map(|head| head.stem)
        {
            if existing != direction.xml() {
                edits.push((start, end, direction.xml()));
            }
        }
    }
    let plain_context = group.single_unflagged_head()
        .and_then(|(attack, _)| attack.clef.map(|clef| (attack.staff, attack.voice, clef)));
    Unit { direction, edits, neighbors: Vec::new(), bar_start, plain_context }
}

pub(super) fn plan(xml: &str, authenticated_chains: &[Vec<Range<usize>>]) -> Vec<Vec<StemEdit>> {
    plan_in_scope(xml, authenticated_chains, Scope::Observation)
}

pub(super) fn plan_productive(
    xml: &str,
    authenticated_chains: &[Vec<Range<usize>>],
) -> Vec<Vec<StemEdit>> {
    plan_in_scope(xml, authenticated_chains, Scope::Production)
}

// The occurrence owner binds the ranges. Musical location and pitch cannot
// substitute for that witness. Every group traversed by one of those ties
// contributes its complete rhythmic unit and independent direction decision.
fn plan_in_scope(
    xml: &str,
    authenticated_chains: &[Vec<Range<usize>>],
    scope: Scope,
) -> Vec<Vec<StemEdit>> {
    if authenticated_chains.is_empty() {
        return Vec::new();
    }
    let Ok(document) = Document::parse(xml) else {
        return Vec::new();
    };
    let mut memberships = BTreeMap::<_, Vec<usize>>::new();
    for (chain_index, chain) in authenticated_chains.iter().enumerate() {
        for range in chain {
            memberships.entry((range.start, range.end)).or_default().push(chain_index);
        }
    }

    let mut units = Vec::new();
    let mut chain_units = vec![Vec::new(); authenticated_chains.len()];
    for part in document.root_element().children().filter(|node| node.has_tag_name("part")) {
        let mut context = PrintContext::default();
        for measure in part.children().filter(|node| node.has_tag_name("measure")) {
            let print = context.for_measure(measure);
            let Some(printed) = collect_attacks(xml, measure, print) else {
                continue;
            };
            let groups = beam_groups(printed.attacks);
            let relations = compare_groups(&groups);
            let visible_voices = if scope == Scope::Production {
                visible_voice_counts(measure)
            } else {
                [0; 2]
            };
            for (group, relation) in groups.iter().zip(relations) {
                let chains = group.attacks.iter().flat_map(|attack| &attack.heads)
                    .filter_map(|head| memberships.get(&head.source)).flatten().copied();
                if chains.clone().next().is_none() {
                    continue;
                }
                for chain in chains {
                    chain_units[chain].push(units.len());
                }
                units.push(proposals_for_unit(
                    group,
                    relation.neighbors.is_empty() && visible_voices[group.staff()] <= 1,
                    &memberships,
                    measure.range().start,
                ));
            }
        }
    }

    for (chain, found) in authenticated_chains.iter().zip(chain_units) {
        let Some((&first, rest)) = found.split_first() else {
            continue;
        };
        let complete = chain.len() >= 2 && found.len() == chain.len()
            && chain.iter().all(|range| !range.is_empty())
            && chain.windows(2).all(|pair| pair[0].end <= pair[1].start);
        let context = units[first].plain_context;
        let eligible = scope == Scope::Observation
            || (context.is_some()
                && rest.iter().all(|&index| units[index].plain_context == context)
                && rest.iter().any(|&index| units[index].bar_start != units[first].bar_start));
        if !complete || !eligible {
            for &index in &found {
                units[index].direction = None;
            }
        }
        for &index in rest {
            if first != index {
                units[first].neighbors.push(index);
                units[index].neighbors.push(first);
            }
        }
    }

    let mut visited = vec![false; units.len()];
    let mut result = Vec::new();
    for root in 0..units.len() {
        let mut pending = vec![root];
        let mut connected = Vec::new();
        while let Some(index) = pending.pop() {
            if !std::mem::replace(&mut visited[index], true) {
                connected.push(index);
                pending.extend(&units[index].neighbors);
            }
        }
        let expected = units[root].direction;
        if expected.is_some() && connected.iter().all(|&index| units[index].direction == expected) {
            let mut edits = connected.iter().flat_map(|&index| &units[index].edits)
                .copied().collect::<Vec<_>>();
            if !edits.is_empty() {
                edits.sort_unstable_by_key(|edit| edit.0);
                result.push(edits);
            }
        }
    }
    result.sort_unstable_by_key(|edits| edits[0].0);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const TREBLE: &str = "<attributes><divisions>1</divisions><clef><sign>G</sign><line>2</line></clef></attributes>";
    const BASS: &str = "<attributes><clef><sign>F</sign><line>4</line></clef></attributes>";

    fn head(step: &str, octave: u8, stem: &str, tie: &str) -> String {
        let (sound, print) = if tie.is_empty() {
            (String::new(), String::new())
        } else {
            (format!("<tie type=\"{tie}\"/>"), format!("<notations><tied type=\"{tie}\"/></notations>"))
        };
        format!("<note><pitch><step>{step}</step><octave>{octave}</octave></pitch>\
            <duration>1</duration>{sound}<voice>1</voice><type>quarter</type>\
            <stem>{stem}</stem>{print}</note>")
    }

    fn score(body: &str) -> String {
        format!("<score-partwise><part id=\"p\"><measure number=\"first\">{TREBLE}{body}</measure></part></score-partwise>")
    }

    fn occurrence_ranges(xml: &str) -> Vec<Range<usize>> {
        Document::parse(xml).unwrap().descendants().filter(|note| note.has_tag_name("note"))
            .map(|note| note.range()).collect()
    }

    #[test]
    fn authenticated_chain_decides_both_units_and_is_a_fixpoint_across_barline() {
        for boundary in ["", "</measure><measure number=\"last\">"] {
            for (step, octave, before, after) in [("C", 5, "up", "down"), ("G", 4, "down", "up")] {
                let left = head(step, octave, before, "start");
                let right = head(step, octave, before, "stop");
                let xml = score(&format!("{left}{boundary}{right}"));
                let expected = score(&format!("{}{boundary}{}", head(step, octave, after, "start"), head(step, octave, after, "stop")));
                let chains = [occurrence_ranges(&xml)];
                let [edits] = plan(&xml, &chains).try_into().unwrap();
                assert_eq!(edits.len(), 2);
                assert!(super::super::matches_planned_stem_edit(&xml, &expected, &edits));
                assert!(plan(&expected, &[occurrence_ranges(&expected)]).is_empty());
                assert!(plan(&xml, &[]).is_empty());
                if boundary.is_empty() {
                    assert!(plan_productive(&xml, &chains).is_empty());
                } else {
                    assert_eq!(plan_productive(&xml, &chains), vec![edits]);
                    assert!(plan_productive(&expected, &[occurrence_ranges(&expected)]).is_empty());
                }
            }
        }
    }

    #[test]
    fn productive_scope_uses_bound_heads_across_barlines_without_measure_labels() {
        let unrelated = head("D", 5, "down", "");
        let left = head("C", 5, "up", "start");
        let right = head("C", 5, "up", "stop")
            .replace("<type>quarter</type>", "<type>half</type>")
            .replace("<duration>1</duration>", "<duration>2</duration>");
        for last in ["6", "105"] {
            let xml = score(&format!(
                "{unrelated}{left}</measure><measure number=\"{last}\">{right}"
            ));
            let ranges = occurrence_ranges(&xml);
            assert!(plan_productive(&xml, &[ranges[1..2].to_vec()]).is_empty());
            assert!(plan_productive(&xml, &[ranges[1..].iter().rev().cloned().collect()]).is_empty());
            let [edits] = plan_productive(&xml, &[ranges[1..].to_vec()]).try_into().unwrap();
            let expected = xml
                .replacen(&left, &left.replace("<stem>up</stem>", "<stem>down</stem>"), 1)
                .replacen(&right, &right.replace("<stem>up</stem>", "<stem>down</stem>"), 1);
            assert!(super::super::matches_planned_stem_edit(&xml, &expected, &edits));
        }
    }

    #[test]
    fn productive_scope_keeps_independent_chains_when_a_witness_is_duplicated() {
        let a = head("C", 5, "up", "start");
        let b = head("C", 5, "up", "stop");
        let c = head("G", 4, "down", "start");
        let d = head("G", 4, "down", "stop");
        let [second, third, fourth] = [8, 16, 64];
        let xml = score(&format!(
            "{a}</measure><measure number=\"{second}\">{b}</measure>\
             <measure number=\"{third}\">{c}</measure><measure number=\"{fourth}\">{d}"
        ));
        let ranges = occurrence_ranges(&xml);
        let left = ranges[..2].to_vec();
        let right = ranges[2..].to_vec();
        let expected = plan_productive(&xml, &[left.clone(), right.clone()]);
        assert_eq!(expected.len(), 2);
        assert_eq!(plan_productive(&xml, &[right.clone(), left.clone()]), expected);
        assert_eq!(plan_productive(&xml, &[left.clone(), right, left]), expected[1..]);
    }

    #[test]
    fn different_clefs_can_disagree_and_preserve_the_entire_chain() {
        let left = head("G", 4, "down", "start");
        let right = head("G", 4, "up", "stop");
        let xml = score(&format!("{left}</measure><measure number=\"last\">{BASS}{right}"));
        assert!(plan(&xml, &[occurrence_ranges(&xml)]).is_empty());
    }

    #[test]
    fn productive_scope_preserves_changed_context_even_when_directions_agree() {
        let left = head("C", 6, "up", "start");
        let right = head("C", 6, "up", "stop");
        let boundary = "</measure><measure number=\"last\">";
        let xml = score(&format!("{left}{boundary}{BASS}{right}"));
        let chains = [occurrence_ranges(&xml)];
        assert_eq!(plan(&xml, &chains).len(), 1);
        assert!(plan_productive(&xml, &chains).is_empty());

        let changed_voice = right.replace("<voice>1</voice>", "<voice>2</voice>");
        let xml = score(&format!("{left}{boundary}{changed_voice}"));
        let chains = [occurrence_ranges(&xml)];
        assert_eq!(plan(&xml, &chains).len(), 1);
        assert!(plan_productive(&xml, &chains).is_empty());
    }

    #[test]
    fn productive_scope_excludes_flagged_or_beamed_heads() {
        let left = head("C", 5, "up", "start")
            .replace("<type>quarter</type>", "<type>eighth</type>");
        let right = head("C", 5, "up", "stop")
            .replace("<duration>1</duration>", "<duration>2</duration>");
        let boundary = "</measure><measure number=\"last\">";
        let xml = score(&format!("{left}{boundary}{right}"))
            .replace("<divisions>1</divisions>", "<divisions>2</divisions>");
        let chains = [occurrence_ranges(&xml)];
        assert_eq!(plan(&xml, &chains).len(), 1);
        assert!(plan_productive(&xml, &chains).is_empty());

        let first = head("D", 5, "up", "").replace(
            "<type>quarter</type>",
            "<type>eighth</type><beam number=\"1\">begin</beam>",
        );
        let beamed = left.replace("</stem>", "</stem><beam number=\"1\">end</beam>");
        let xml = score(&format!("{first}{beamed}{boundary}{right}"))
            .replace("<divisions>1</divisions>", "<divisions>2</divisions>");
        let chains = [occurrence_ranges(&xml)[1..].to_vec()];
        assert_eq!(plan(&xml, &chains).len(), 1);
        assert!(plan_productive(&xml, &chains).is_empty());
    }

    #[test]
    fn productive_scope_excludes_overlap_octave_context_and_middle_line() {
        let left = head("C", 6, "up", "start");
        let right = head("C", 6, "up", "stop");
        let boundary = "</measure><measure number=\"last\">";
        let rival = head("D", 5, "down", "").replace("<voice>1</voice>", "<voice>2</voice>");
        let xml = score(&format!(
            "{left}<backup><duration>1</duration></backup>{rival}{boundary}{right}"
        ));
        let ranges = occurrence_ranges(&xml);
        assert!(plan_productive(&xml, &[vec![ranges[0].clone(), ranges[2].clone()]]).is_empty());

        let shifted = r#"<direction><direction-type><octave-shift type="down" size="8"/></direction-type><staff>1</staff></direction>"#;
        let xml = score(&format!("{shifted}{left}{boundary}{right}"));
        assert!(plan_productive(&xml, &[occurrence_ranges(&xml)]).is_empty());

        let left = head("B", 4, "up", "start");
        let right = head("B", 4, "up", "stop");
        let xml = score(&format!("{left}{boundary}{right}"));
        assert!(plan_productive(&xml, &[occurrence_ranges(&xml)]).is_empty());
    }

    #[test]
    fn productive_scope_respects_nonoverlapping_visible_voices_on_the_same_staff() {
        let left = head("C", 5, "up", "start");
        let right = head("C", 5, "up", "stop");
        let rival = head("D", 5, "down", "").replace("<voice>1</voice>", "<voice>2</voice>");
        let rest = "<note><rest/><duration>1</duration><voice>2</voice><type>quarter</type></note>";
        let hidden = rival.replace("<note>", "<note print-object=\"no\">");
        let other_staff = rival.replace("</stem>", "</stem><staff>2</staff>");
        let second = 2;
        for (rival, allowed) in [
            (rival.as_str(), false), (rest, false), (&hidden, true), (&other_staff, true),
        ] {
            let xml = score(&format!(
                "<forward><duration>1</duration></forward>{left}\
                 <backup><duration>2</duration></backup>{rival}\
                 </measure><measure number=\"{second}\">{right}"
            ));
            let ranges = occurrence_ranges(&xml);
            let chains = [vec![ranges[0].clone(), ranges[2].clone()]];
            assert_eq!(plan(&xml, &chains).len(), 1);
            assert_eq!(!plan_productive(&xml, &chains).is_empty(), allowed);
        }
    }

    #[test]
    fn a_missing_occurrence_does_not_suppress_an_independent_chain() {
        let left = head("C", 5, "up", "start");
        let incomplete = head("C", 5, "up", "stop").replace("<note>", "<note print-object=\"no\">");
        let independent_left = head("G", 4, "down", "start");
        let independent_right = head("G", 4, "down", "stop");
        let xml = score(&format!("{left}{incomplete}{independent_left}{independent_right}"));
        let ranges = occurrence_ranges(&xml);
        let [edits] = plan(&xml, &[ranges[..2].to_vec(), ranges[2..].to_vec()]).try_into().unwrap();
        assert_eq!(edits.len(), 2);
        assert!(edits[0].0 >= ranges[2].start);
        assert!(edits.iter().all(|edit| edit.2 == "<stem>up</stem>"));
    }

    #[test]
    fn shared_rhythmic_unit_requires_all_tied_heads_to_be_bound() {
        let a = head("C", 5, "up", "start");
        let b = head("E", 5, "up", "start").replace("<pitch>", "<chord/><pitch>");
        let c = head("C", 5, "up", "stop");
        let d = head("E", 5, "up", "stop").replace("<pitch>", "<chord/><pitch>");
        let xml = score(&format!("{a}{b}</measure><measure number=\"last\">{c}{d}"));
        let rows = occurrence_ranges(&xml);
        let first = vec![rows[0].clone(), rows[2].clone()];
        assert!(plan(&xml, std::slice::from_ref(&first)).is_empty());
        let second = vec![rows[1].clone(), rows[3].clone()];
        let chains = [first, second];
        let [edits] = plan(&xml, &chains).try_into().unwrap();
        assert_eq!(edits.len(), 4);
        assert!(plan_productive(&xml, &chains).is_empty());
    }
}
