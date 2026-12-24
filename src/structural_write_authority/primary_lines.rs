//! Partition simultaneous, producer-bound lines before writing any note.
//! Channel numbers are opaque. An equal optimum has no musical authority.
use super::ordered_received_beam_readback::OwnerEdgeReadback::{Present, SplitVoice};
use super::original_beam_member_channel::{selected_master_edge_states, verify_master_retention};
use super::primary_beam_tie_trials::primary_edges;
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

type Sources = BTreeSet<usize>;
type Assignment = BTreeMap<usize, usize>;

// Each input line is indivisible. No assignment to a single member is made
// before all simultaneous partners are known. Compare complete permutations.
fn choose(lines: &[Vec<(usize, usize)>]) -> Option<Assignment> {
    let labels: Sources = lines.iter().flatten().map(|&(_, c)| c).collect();
    let count = lines.iter().map(Vec::len).sum::<usize>();
    let ids: Sources = lines.iter().flatten().map(|&(s, _)| s).collect();
    if lines.len() < 2
        || lines.len() > labels.len()
        || labels.len() > 4
        || lines.iter().any(Vec::is_empty)
        || ids.len() != count
    {
        return None;
    }
    let mut plans = vec![(Assignment::new(), 0usize)];
    for line in lines {
        let mut next = Vec::new();
        for (plan, cost) in plans {
            for &channel in &labels {
                // An isolated counterpoint supplies evidence of occupancy, never
                // authority to move that one attack to another channel.
                if (line.len() == 1 && line[0].1 != channel) || plan.values().any(|&v| v == channel)
                {
                    continue;
                }
                let mut candidate = plan.clone();
                candidate.extend(line.iter().map(|&(source, _)| (source, channel)));
                next.push((
                    candidate,
                    cost + line.iter().filter(|&&(_, c)| c != channel).count(),
                ));
            }
        }
        plans = next;
    }
    let best = plans.iter().map(|p| p.1).min()?;
    let mut winners = plans.into_iter().filter(|p| p.1 == best && best > 0);
    let first = winners.next()?;
    winners.next().is_none().then_some(first.0)
}

fn connect(graph: &mut BTreeMap<usize, Sources>, a: usize, b: usize) {
    graph.entry(a).or_default().insert(b);
    graph.entry(b).or_default().insert(a);
}

fn closure(graph: &BTreeMap<usize, Sources>, first: usize) -> Sources {
    let mut seen = Sources::new();
    let mut todo = vec![first];
    while let Some(source) = todo.pop() {
        if seen.insert(source)
            && let Some(more) = graph.get(&source)
        {
            todo.extend(more.iter().copied());
        }
    }
    seen
}

struct Window<'a> {
    rows: BTreeMap<usize, Vec<&'a FinalChordWrittenOccurrence>>,
    sealed: Vec<Sources>,
    graph: BTreeMap<usize, Sources>,
}

impl<'a> Window<'a> {
    fn new(canonical: &'a CanonicalFinalChordStructuralPlan) -> Option<Self> {
        let mut graph = BTreeMap::new();
        let mut rows = BTreeMap::<_, Vec<_>>::new();
        let mut bars = BTreeMap::<_, Vec<_>>::new();
        for row in canonical.written_projection.as_ref()?.occurrences.iter() {
            rows.entry(row.source_event_id).or_default().push(row);
            bars.entry((row.measure, row.staff)).or_default().push(row);
        }
        for chain in rows.values_mut() {
            chain.sort_by_key(|r| (r.measure, r.onset));
        }
        for bar in bars.values_mut() {
            bar.sort_by_key(|r| r.onset);
            for (i, left) in bar.iter().enumerate() {
                for right in &bar[i + 1..] {
                    if right.onset >= left.end {
                        break;
                    }
                    if left.onset < right.end {
                        connect(&mut graph, left.source_event_id, right.source_event_id);
                    }
                }
            }
        }
        let sealed = canonical
            .allocation_original_beam_groups()
            .map(|group| group.allocation_sources())
            .collect::<Vec<_>>();
        for group in &sealed {
            let &first = group.first()?;
            for &source in group {
                connect(&mut graph, first, source);
            }
        }
        Some(Self {
            rows,
            sealed,
            graph,
        })
    }

    fn partition(
        &self,
        canonical: &CanonicalFinalChordStructuralPlan,
        channels: &FrozenSerializationVoiceChannelPlan,
        ids: &Sources,
    ) -> Result<(Assignment, Sources), &'static str> {
        let mut frame = None;
        let mut lines = BTreeMap::<_, Vec<_>>::new();
        let mut sealed = Sources::new();
        for group in self.sealed.iter().filter(|g| !g.is_disjoint(ids)) {
            if !group.is_subset(ids) || !canonical.proves_common_original_notation_voice(group) {
                return Err("unbound_primary_group");
            }
            sealed.extend(group);
        }
        for &source in ids {
            let notes = self.rows.get(&source).ok_or("missing_source")?;
            let first = *notes.first().ok_or("missing_fragment")?;
            let voice = canonical
                .sealed_notation_line(source, first.attack_id)
                .ok_or("missing_line")?;
            let mut end = None;
            let mut fragments = Sources::new();
            for row in notes {
                let key = (row.measure, row.staff);
                if frame.replace(key).is_some_and(|k| k != key)
                    || row.is_grace
                    || row.onset >= row.end
                    || !row.has_pitched_chord_anchor
                    || row.chord_anchor_start != row.projected_note_start
                {
                    return Err("unsupported_note_or_frame");
                }
                // A written continuation cannot create a second vote. Its
                // attack and all consecutive intervals must agree exactly.
                if row.attack_id != first.attack_id
                    || row.pitch_midi != first.pitch_midi
                    || !fragments.insert(row.fragment_id)
                    || end.replace(row.end).is_some_and(|prior| prior != row.onset)
                {
                    return Err("unbound_fragment_chain");
                }
            }
            let label = channels
                .channel_for_source(source)
                .ok_or("unbound_channel")?;
            lines.entry(voice).or_default().push((source, label));
        }
        for line in lines.values() {
            let members = line.iter().map(|p| p.0).collect::<Sources>();
            if !canonical.proves_common_original_notation_voice(&members) {
                return Err("unbound_countervoice");
            }
        }
        let choice =
            choose(&lines.into_values().collect::<Vec<_>>()).ok_or("no_unique_partition")?;
        for &source in ids {
            if self.rows[&source].len() > 1
                && choice.get(&source).copied() != channels.channel_for_source(source)
            {
                return Err("fixed_fragment_chain");
            }
        }
        Ok((choice, ids.difference(&sealed).copied().collect()))
    }
}

impl FrozenSerializationVoiceChannelPlan {
    pub(crate) fn checked_primary_lines(
        &self,
        canonical: &CanonicalFinalChordStructuralPlan,
        attacks: &[FrozenVoiceAttackEvidenceRow],
        original: &ActualSourceBeamBindingObservation,
        before: &FrozenSerializedVoicePlan,
        gaps: &[crate::midi_seed::SourceVoiceGap],
        out: &mut String,
    ) -> Option<(Self, FrozenSerializedVoicePlan)> {
        let mut reference = before.clone();
        reference.bind_source_voice_gaps(gaps.to_vec());
        let before = &reference;
        let edges = primary_edges(canonical, original).ok()?;
        if !edges.iter().any(|edge| {
            self.channel_for_source(edge.left.source) != self.channel_for_source(edge.right.source)
        }) {
            return None;
        }
        let states = selected_master_edge_states(canonical, original, before).ok()?;
        let split = |edge: &&ordered_received_beam_readback::OwnerEdge<'_>| {
            states.get(&(edge.left.fragment, edge.right.fragment)) == Some(&SplitVoice)
        };
        let open = edges.iter().filter(split).count();
        let kept = states.values().filter(|&&v| v == Present).count();
        if open == 0 {
            return None;
        }
        let mut model = Window::new(canonical)?;
        for edge in &edges {
            connect(&mut model.graph, edge.left.source, edge.right.source);
        }
        let reuse = cross_role_channel_sharing::ProjectionReuse::new(canonical, original)
            .with_source_voice_gaps(before);
        let mut seen = Sources::new();
        let mut total = Assignment::new();
        let mut partners = Sources::new();
        let mut expected = BTreeSet::new();
        let mut pending = 0;
        // The serialized cursor belongs to a whole measure. Independently
        // assigned windows using the same staff must prove their rest and
        // forward resources together before any of them can be admitted.
        type Batch = (Assignment, Sources, BTreeSet<(usize, usize)>);
        let mut batches = BTreeMap::<(usize, u8), Batch>::new();
        for edge in edges.iter().filter(split) {
            if seen.contains(&edge.left.source) {
                continue;
            }
            let ids = closure(&model.graph, edge.left.source);
            seen.extend(&ids);
            let targets = edges
                .iter()
                .filter(split)
                .filter(|e| ids.contains(&e.left.source))
                .map(|e| (e.left.fragment, e.right.fragment))
                .collect::<BTreeSet<_>>();
            let check = (|| -> io::Result<_> {
                let (choice, counter) = model
                    .partition(canonical, self, &ids)
                    .map_err(io::Error::other)?;
                if edges.iter().any(|e| {
                    ids.contains(&e.left.source)
                        && choice.get(&e.left.source) != choice.get(&e.right.source)
                }) {
                    return Err(io::Error::other("primary_line_not_closed"));
                }
                Ok((choice, counter))
            })();
            match check {
                Ok((choice, counter)) => {
                    let first = model.rows.get(&edge.left.source)?.first()?;
                    let batch = batches.entry((first.measure, first.staff)).or_default();
                    batch.0.extend(choice);
                    batch.1.extend(counter);
                    batch.2.extend(targets);
                }
                Err(why) => {
                    pending += targets.len();
                    let _ = writeln!(
                        out,
                        "PrimaryLineWindow: pairs={targets:?} blocked={why} authority=none"
                    );
                }
            }
        }
        for (choice, counter, targets) in batches.into_values() {
            match self.checked_original_component_allocation(
                canonical,
                attacks,
                original,
                before,
                (choice.clone(), counter.clone(), false),
                &reuse,
            ) {
                Ok(_) => {
                    total.extend(choice);
                    partners.extend(counter);
                    expected.extend(targets);
                }
                Err(why) => {
                    pending += targets.len();
                    let _ = writeln!(
                        out,
                        "PrimaryLineWindow: pairs={targets:?} blocked={why} authority=none"
                    );
                }
            }
        }
        let _ = writeln!(
            out,
            "PrimaryLineProof: protected={kept} split={open} proposed={} pending={pending} authority=none",
            expected.len()
        );
        if total.is_empty() || pending + expected.len() != open {
            return None;
        }
        let result = (|| -> io::Result<_> {
            let (channels, mut voices) = self.checked_original_component_allocation(
                canonical,
                attacks,
                original,
                before,
                (total, partners, false),
                &reuse,
            )?;
            voices.bind_source_voice_gaps(gaps.to_vec());
            if voices.source_voice_gaps.len() != gaps.len() {
                return Err(io::Error::other("incomplete_source_gaps"));
            }
            let gained = verify_master_retention(out, canonical, original, before, &voices)?;
            if gained.iter().copied().collect::<BTreeSet<_>>() != expected {
                return Err(io::Error::other("unconfirmed_primary_line_change"));
            }
            Ok((channels, voices))
        })();
        match result {
            Ok(pair) => {
                let _ = writeln!(
                    out,
                    "PrimaryLineSelection: admitted={expected:?} lost=0 authority=original_owner"
                );
                Some(pair)
            }
            Err(why) => {
                let _ = writeln!(out, "PrimaryLineSelection: refused={why} authority=none");
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn primary_lines_are_atomic_under_channel_and_source_renaming() {
        for [a, b] in [[1, 3], [13, 7]] {
            let lines = [vec![(55, a), (8, b), (88, b)], vec![(5, b), (6, a)]];
            let p = choose(&lines).unwrap();
            assert_eq!(
                p,
                Assignment::from([(55, b), (8, b), (88, b), (5, a), (6, a)])
            );
            let mut other = lines;
            other.reverse();
            assert_eq!(choose(&other), Some(p));
        }
    }
    #[test]
    fn no_voice_vote_from_ties_repeated_sources_or_overflow() {
        let tied = [vec![(1, 1), (2, 2)], vec![(3, 2), (4, 1)]];
        assert!(choose(&tied).is_none());
        assert!(choose(&[vec![(1, 1), (2, 2)], vec![(1, 2)]]).is_none());
        assert!(choose(&[vec![(1, 1)], vec![(2, 2)], vec![(3, 1)]]).is_none());
        assert!(choose(&[vec![(1, 1)], vec![(2, 2)]]).is_none());
    }
    #[test]
    fn isolated_counterpoint_can_disambiguate_but_never_move() {
        for [a, b] in [[7, 9], [9, 7]] {
            let l = vec![(81, b), (82, a), (83, a)];
            let c = vec![(51, a)];
            let fixed = Assignment::from([(81, b), (82, b), (83, b), (51, a)]);
            assert_eq!(choose(&[c.clone(), l.clone()]), Some(fixed.clone()));
            assert_eq!(choose(&[l, c]), Some(fixed));
        }
    }

    #[test]
    fn two_conflicting_fixed_voices_cannot_be_relabelled() {
        assert!(choose(&[vec![(5, 8)], vec![(1, 8)], vec![(4, 9), (3, 7)]]).is_none());
    }

    #[test]
    fn only_overlapping_or_linked_sources_enter_a_window() {
        let mut g = BTreeMap::new();
        connect(&mut g, 4, 7);
        connect(&mut g, 8, 7);
        connect(&mut g, 9, 10);
        assert_eq!(closure(&g, 4), Sources::from([4, 7, 8]));
        assert_eq!(closure(&g, 10), Sources::from([9, 10]));
    }
}
