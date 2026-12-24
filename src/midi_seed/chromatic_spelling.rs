use super::{MidiKeySignature, MidiSeedRhythmicCourses, written_seed_pitch};
#[cfg(test)]
use crate::model::key_spelling::diatonic_spelling;
use crate::model::key_spelling::natural_pitch_class;
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
const STEPS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
type SeedPitch = (&'static str, i32, i32);
type SpellingSite = (usize, u8, i32);

/// Each component contains all changed original sources sharing any local
/// spelling site, including sites reached through tied fragments.
#[derive(Debug, Default)]
pub(super) struct ChromaticSpellingPlan {
    pub(super) targets: BTreeMap<usize, SeedPitch>,
    pub(super) components: Vec<BTreeSet<usize>>,
}

#[derive(Clone, Copy, Debug)]
struct Head {
    source: usize,
    staff: u8,
    bar: usize,
    bar_start: i64,
    begin: i64,
    end: i64,
    midi: i32,
    pitch: SeedPitch,
    tie_start: bool,
    tie_stop: bool,
}

impl Head {
    fn pitch_class(self) -> i32 {
        self.midi.rem_euclid(12)
    }

    fn site(self) -> SpellingSite {
        (self.bar, self.staff, self.pitch_class())
    }

    /// Beats are counted from the bar line. A short pickup would otherwise
    /// shift every later beat of the piece across the written one.
    fn beat_start(self, unit: i64) -> i64 {
        self.begin - (self.begin - self.bar_start).rem_euclid(unit)
    }
}

/// Called on the bound pre-seal occurrence inventory. The key is the
/// already established opening signature, regardless of how it was obtained.
pub(super) fn planned_spellings(
    seed: &MidiSeedRhythmicCourses,
    signature: MidiKeySignature,
) -> Result<ChromaticSpellingPlan> {
    let fifths = i32::from(signature.fifths);
    ensure!(
        (-7..=7).contains(&fifths),
        "Invalid bound Seed key signature"
    );
    let key = Some(signature);
    ensure!(seed.metric.divisions > 0, "Invalid spelling clock");
    ensure!(
        seed.planned.len() == seed.occurrences.len(),
        "Chromatic Seed spelling needs a complete occurrence inventory"
    );
    let sources = seed
        .sources
        .iter()
        .map(|source| (source.source_ordinal, source))
        .collect::<BTreeMap<_, _>>();
    let staves = seed
        .courses
        .iter()
        .map(|course| (course.creation, course.staff))
        .collect::<BTreeMap<_, _>>();
    let mut heads = Vec::new();
    for (planned, emitted) in seed.planned.iter().zip(&seed.occurrences) {
        ensure!(
            planned.course == emitted.course
                && planned.interval == emitted.interval
                && planned.source == emitted.source,
            "Chromatic Seed spelling lost its emitted occurrence binding"
        );
        let Some(source) = emitted.source else {
            continue;
        };
        let original = sources.get(&source).context("Missing Seed pitch source")?;
        let staff = *staves
            .get(&emitted.course)
            .context("Missing Seed pitch course")?;
        ensure!(
            planned.pitch == Some(original.midi) && original.staff == staff,
            "Chromatic Seed spelling lost its original pitch or staff"
        );
        let bar = seed
            .metric
            .ordinal_at(emitted.interval.start)
            .context("Missing Seed metric scope for pitch")?;
        let bar_start = seed
            .metric
            .measure(bar)
            .context("Missing Seed bar line for pitch")?
            .start;
        heads.push(Head {
            source,
            staff,
            bar,
            bar_start,
            begin: emitted.interval.start,
            end: emitted.interval.end,
            midi: original.midi,
            pitch: written_seed_pitch(original.midi, key),
            tie_start: planned.tie_start,
            tie_stop: planned.tie_stop,
        });
    }
    Ok(plan_heads(
        &heads,
        fifths,
        signature.minor,
        seed.metric.divisions,
    ))
}

#[derive(Clone, Copy)]
struct Attack {
    first: Head,
    end: i64,
    bound: bool,
}

fn original_attacks(heads: &[Head]) -> Vec<Attack> {
    let mut by_source = BTreeMap::<usize, Vec<Head>>::new();
    for &head in heads {
        by_source.entry(head.source).or_default().push(head);
    }
    by_source
        .into_values()
        .map(|mut fragments| {
            fragments.sort_unstable_by_key(|head| (head.begin, head.end));
            let first = fragments[0];
            let bound = fragments.iter().enumerate().all(|(index, head)| {
                head.pitch == first.pitch
                    && head.midi == first.midi
                    && head.tie_stop == (index > 0)
                    && head.tie_start == (index + 1 < fragments.len())
                    && (index == 0 || fragments[index - 1].end == head.begin)
            });
            Attack {
                first,
                end: fragments.last().expect("nonempty source chain").end,
                bound,
            }
        })
        .collect()
}

#[cfg(test)]
fn pitch_on_letter(step: &'static str, midi: i32) -> SeedPitch {
    let delta = midi - natural_pitch_class(step).expect("known pitch letter");
    let alter = (delta + 6).rem_euclid(12) - 6;
    (step, alter, (delta - alter).div_euclid(12) - 1)
}

fn window(midi: i32, low: i32) -> i32 {
    low + (7 * midi.rem_euclid(12) - low).rem_euclid(12)
}

fn scale(midi: i32, k: i32) -> Option<i32> {
    let q = window(midi, k - 1);
    (q <= k + 5).then_some(q)
}

fn written(q: i32, midi: i32) -> SeedPitch {
    let step = ["F", "C", "G", "D", "A", "E", "B"][(q + 1).rem_euclid(7) as usize];
    let alter = (q + 1).div_euclid(7);
    let octave =
        (midi - natural_pitch_class(step).expect("natural step") - alter).div_euclid(12) - 1;
    (step, alter, octave)
}

fn double(q: i32) -> bool {
    (q + 1).div_euclid(7).abs() > 1
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Reason {
    Resolution,
    Chord,
    Table,
}

#[derive(Default)]
struct Evidence {
    // All indexes are built before any spelling is changed.
    onsets: BTreeMap<u8, BTreeMap<i64, BTreeSet<i32>>>,
    beats: BTreeMap<i64, u16>,
    sounding: BTreeMap<i64, u16>,
}

impl Evidence {
    fn build(attacks: &[Attack], unit: i64) -> Self {
        let mut data = Self::default();
        let mut by_time = BTreeMap::<i64, Vec<Attack>>::new();
        for &a in attacks {
            let h = a.first;
            if !a.bound || h.begin >= a.end {
                continue;
            }
            data.onsets
                .entry(h.staff)
                .or_default()
                .entry(h.begin)
                .or_default()
                .insert(h.midi);
            by_time.entry(h.begin).or_default().push(a);
        }
        // Only visit beats with attacks. Per class the last release suffices,
        // including held notes and duplicated voices. Endpoints are exclusive.
        let mut until = [i64::MIN; 12];
        for (t, group) in by_time {
            // Every attack at one instant lies in the same bar.
            let beat = group[0].first.beat_start(unit);
            for a in group {
                let end = &mut until[a.first.pitch_class() as usize];
                *end = (*end).max(a.end);
            }
            let mut active = 0u16;
            let mask = data.beats.entry(beat).or_default();
            for (pc, &end) in until.iter().enumerate() {
                if end > t {
                    active |= 1 << pc;
                }
                if end > beat {
                    *mask |= 1 << pc;
                }
            }
            data.sounding.insert(t, active);
        }
        data
    }

    fn resolution(&self, h: Head, k: i32) -> Option<i32> {
        use std::ops::Bound::{Excluded, Unbounded};
        let (_, next) = self
            .onsets
            .get(&h.staff)?
            .range((Excluded(h.begin), Unbounded))
            .next()?;
        let dir = match (next.contains(&(h.midi + 1)), next.contains(&(h.midi - 1))) {
            (true, false) => 1,
            (false, true) => -1,
            _ => return None,
        };
        let q = scale(h.midi + dir, k)? + 5 * dir;
        (k - 5..=k + 9).contains(&q).then_some(q)
    }

    fn chord(&self, h: Head, k: i32, unit: i64) -> Option<i32> {
        let beat = self.beats.get(&h.beat_start(unit))?;
        let mut candidate = None;
        for (distance, delta) in [(4, 4), (3, -3)] {
            let root = h.midi - distance;
            let Some(r) = scale(root, k) else {
                continue;
            };
            let witnesses = (1_u16 << root.rem_euclid(12)) | (1_u16 << (root + 7).rem_euclid(12));
            if beat & witnesses != witnesses {
                continue;
            }
            let q = r + delta;
            if candidate.is_some() {
                return None;
            }
            candidate = Some((q, witnesses));
        }
        let (q, witnesses) = candidate?;
        // Never infer a double alteration from a released or future chord member.
        (!double(q) || self.sounding[&h.begin] & witnesses == witnesses).then_some(q)
    }

    fn choose(&self, h: Head, k: i32, minor: bool, unit: i64) -> (i32, Reason) {
        if let Some(q) = self.resolution(h, k) {
            return (q, Reason::Resolution);
        }
        if let Some(q) = self.chord(h, k, unit) {
            return (q, Reason::Chord);
        }
        let q = window(h.midi, k - if minor { 3 } else { 4 });
        (
            if q > 12 {
                q - 12
            } else if q < -8 {
                q + 12
            } else {
                q
            },
            Reason::Table,
        )
    }
}

fn proposals_for(attacks: &[Attack], k: i32, minor: bool, unit: i64) -> BTreeMap<usize, SeedPitch> {
    let evidence = Evidence::build(attacks, unit);
    let mut groups = BTreeMap::<(usize, i32), Vec<(Head, i32, Reason)>>::new();
    for a in attacks {
        let h = a.first;
        if !a.bound || h.begin >= a.end || scale(h.midi, k).is_some() {
            continue;
        }
        let (q, reason) = evidence.choose(h, k, minor, unit);
        groups
            .entry((h.bar, h.midi))
            .or_default()
            .push((h, q, reason));
    }
    let mut proposals = BTreeMap::new();
    for group in groups.values() {
        let mut strong = BTreeMap::<i64, BTreeSet<i32>>::new();
        for &(h, q, r) in group {
            if r != Reason::Table {
                strong.entry(h.begin).or_default().insert(q);
            }
        }
        // Simultaneous conflicting witnesses must not depend on voice order.
        if strong.values().any(|qs| qs.len() != 1) {
            continue;
        }
        let first = strong.values().next().and_then(|qs| qs.first()).copied();
        for &(h, q, _) in group {
            let selected = first.filter(|&x| !double(x) || x == q).unwrap_or(q);
            let pitch = written(selected, h.midi);
            if pitch != h.pitch {
                proposals.insert(h.source, pitch);
            }
        }
    }
    neighbours(attacks, k, &mut proposals);
    proposals
}

/// Position on the line of fifths of an already written pitch.
fn fifth(p: SeedPitch) -> Option<i32> {
    let step = ["F", "C", "G", "D", "A", "E", "B"]
        .iter()
        .position(|&s| s == p.0)?;
    Some(i32::try_from(step).ok()? - 1 + 7 * p.1)
}

/// A grace note one or two semitones away from its main note is its upper or
/// lower neighbour, so it takes the adjacent letter. The main note is read
/// after its own spelling. A foreign grace note further away, or one between
/// two equally close main notes with different answers, stays as it was.
fn neighbours(attacks: &[Attack], k: i32, proposals: &mut BTreeMap<usize, SeedPitch>) {
    let mut found = Vec::new();
    for a in attacks {
        let g = a.first;
        if !a.bound || g.begin != a.end || scale(g.midi, k).is_some() {
            continue;
        }
        let hosts = attacks.iter().filter_map(|b| {
            let h = b.first;
            let d = g.midi - h.midi;
            let same = h.staff == g.staff && h.begin == g.begin && b.end > h.begin;
            let turn = match d.abs() {
                1 => -5 * d,
                2 => d,
                _ => return None,
            };
            let pitch = proposals.get(&h.source).copied().unwrap_or(h.pitch);
            same.then(|| Some((d.abs(), fifth(pitch)? + turn))).flatten()
        });
        let hosts = hosts.collect::<BTreeSet<_>>();
        let Some(&(near, q)) = hosts.first() else {
            continue;
        };
        if hosts.iter().filter(|x| x.0 == near).count() == 1 && !double(q) {
            let pitch = written(q, g.midi);
            if pitch != g.pitch {
                found.push((g.source, pitch));
            }
        }
    }
    proposals.extend(found);
}

#[derive(Default)]
struct ProjectedSite {
    spellings: BTreeSet<(&'static str, i32)>,
    changed_sources: BTreeSet<usize>,
}

fn project_groups(
    heads: &[Head],
    proposals: &BTreeMap<usize, SeedPitch>,
    bound: &BTreeSet<usize>,
) -> ChromaticSpellingPlan {
    let mut sites = BTreeMap::<SpellingSite, ProjectedSite>::new();
    let mut touched = BTreeMap::<usize, BTreeSet<SpellingSite>>::new();
    let mut octave_changes = BTreeSet::new();
    for &head in heads {
        let site = head.site();
        let projected = sites.entry(site).or_default();
        let pitch = if let Some(&proposal) = proposals.get(&head.source) {
            projected.changed_sources.insert(head.source);
            touched.entry(head.source).or_default().insert(site);
            if proposal.2 != head.pitch.2
                && (!bound.contains(&head.source)
                    || super::tonal_spelling::spelling_midi(proposal) != Some(head.midi)
                    || super::tonal_spelling::spelling_midi(head.pitch) != Some(head.midi))
            {
                octave_changes.insert(head.source);
            }
            proposal
        } else {
            head.pitch
        };
        projected.spellings.insert((pitch.0, pitch.1));
    }

    let mut plan = ChromaticSpellingPlan::default();
    let mut visited = BTreeSet::new();
    let mut visited_sites = BTreeSet::new();
    for &source in touched.keys() {
        if visited.contains(&source) {
            continue;
        }
        let mut pending = vec![source];
        let mut component = BTreeSet::new();
        let mut consistent = true;
        while let Some(member) = pending.pop() {
            if !visited.insert(member) {
                continue;
            }
            component.insert(member);
            consistent &= !octave_changes.contains(&member);
            for site in &touched[&member] {
                if visited_sites.insert(*site) {
                    consistent &= sites[site].spellings.len() == 1;
                    pending.extend(sites[site].changed_sources.iter().copied());
                }
            }
        }
        if consistent {
            plan.targets
                .extend(component.iter().map(|&member| (member, proposals[&member])));
            plan.components.push(component);
        }
    }
    plan
}

fn plan_heads(heads: &[Head], fifths: i32, minor: bool, unit: i64) -> ChromaticSpellingPlan {
    let attacks = original_attacks(heads);
    let proposals = proposals_for(&attacks, fifths, minor, unit);
    let bound = attacks
        .iter()
        .filter(|a| a.bound)
        .map(|a| a.first.source)
        .collect();
    project_groups(heads, &proposals, &bound)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root_for_signature(fifths: i32) -> (i32, SeedPitch) {
        (48..60)
            .find_map(|midi| {
                let (step, _) = diatonic_spelling(fifths, midi)?;
                let index = STEPS.iter().position(|&letter| letter == step)?;
                let third = pitch_on_letter(STEPS[(index + 2) % 7], midi + 4);
                let key = Some(MidiKeySignature {
                    fifths: i8::try_from(fifths).unwrap(),
                    minor: false,
                });
                (diatonic_spelling(fifths, midi + 4).is_none()
                    && third.1.abs() <= 1
                    && written_seed_pitch(midi + 4, key) != third
                    && written_seed_pitch(midi + 4, key).2 == third.2
                    && written_seed_pitch(midi + 7, key)
                        == pitch_on_letter(STEPS[(index + 4) % 7], midi + 7))
                .then_some((midi, third))
            })
            .expect("synthetic chord with a chromatic third")
    }

    fn head(source: usize, midi: i32, fifths: i32) -> Head {
        Head {
            source,
            staff: 1,
            bar: 0,
            bar_start: 0,
            begin: 12,
            end: 36,
            midi,
            pitch: written_seed_pitch(
                midi,
                Some(MidiKeySignature {
                    fifths: i8::try_from(fifths).unwrap(),
                    minor: false,
                }),
            ),
            tie_start: false,
            tie_stop: false,
        }
    }

    fn triad(fifths: i32) -> ([Head; 3], SeedPitch) {
        let (root, third) = root_for_signature(fifths);
        (
            [
                head(0, root, fifths),
                head(1, root + 4, fifths),
                head(2, root + 7, fifths),
            ],
            third,
        )
    }

    #[test]
    fn writes_only_the_bound_foreign_third_of_the_sounding_chord() {
        for fifths in [0, 1, 3] {
            let (mut heads, third) = triad(fifths);
            heads[0].staff = 2;
            heads[0].begin = 0;
            let plan = plan_heads(&heads, fifths, false, 12);
            assert_eq!(plan.targets, BTreeMap::from([(1, third)]));
            assert_eq!(plan.components, vec![BTreeSet::from([1])]);
        }
    }

    #[test]
    fn beats_follow_the_bar_line_after_a_short_pickup() {
        // Third and fifth of the foreign chord end with the first beat. The
        // chromatic tone enters on the second and falls to the next bar.
        let unit = 12;
        for pickup in [0, unit / 2, unit] {
            let at = |source, midi, begin: i64, end: i64| Head {
                bar_start: pickup,
                begin: pickup + begin,
                end: pickup + end,
                ..head(source, midi, 4)
            };
            let heads = [
                at(0, 63, 6, 12),
                at(1, 48, 12, 18),
                at(2, 68, 15, 18),
                at(3, 48, 18, 24),
                Head {
                    bar: 1,
                    bar_start: pickup + 24,
                    ..at(4, 47, 24, 48)
                },
            ];
            // C is already written for the chromatic bass, so nothing changes.
            assert!(plan_heads(&heads, 4, false, unit).targets.is_empty());
        }
    }

    #[test]
    fn a_grace_note_takes_the_letter_next_to_its_main_note() {
        let grace = |source, midi, fifths| Head {
            end: 12,
            ..head(source, midi, fifths)
        };
        let read = |g: i32, h: i32, fifths| {
            let heads = [grace(0, g, fifths), head(1, h, fifths)];
            plan_heads(&heads, fifths, false, 12).targets.get(&0).copied()
        };
        for octave in [0, 12] {
            let at = 3 + octave / 12;
            // Two semitones above G sharp in four sharps: A sharp.
            assert_eq!(read(58 + octave, 56 + octave, 4), Some(("A", 1, at)));
            // One semitone above A in no key: B flat is written already.
            assert_eq!(read(58 + octave, 57 + octave, 0), None);
            // One semitone below B in no key: A sharp.
            assert_eq!(read(58 + octave, 59 + octave, 0), Some(("A", 1, at)));
            // A third is no neighbour.
            assert_eq!(read(58 + octave, 55 + octave, 4), None);
        }
    }

    #[test]
    fn released_missing_and_unbound_witnesses_grant_no_third() {
        let fifths = 0;
        let (heads, _) = triad(fifths);
        let mut released = heads;
        released[0].begin = 0;
        released[0].end = released[1].begin;
        assert!(plan_heads(&released, fifths, false, 12).targets.is_empty());
        assert!(
            plan_heads(&heads[..2], fifths, false, 12)
                .targets
                .is_empty()
        );
        let mut unbound = heads;
        unbound[2].tie_stop = true;
        assert!(plan_heads(&unbound, fifths, false, 12).targets.is_empty());
        let mut with_seventh = heads.to_vec();
        with_seventh.push(head(3, heads[0].midi + 10, fifths));
        // A seventh does not invalidate a unique triadic reading.
        assert_eq!(
            plan_heads(&with_seventh, fifths, false, 12).targets.get(&1),
            Some(&triad(fifths).1)
        );
    }

    #[test]
    fn a_local_conflict_blocks_every_linked_source_and_no_unrelated_source() {
        let fifths = 0;
        let (heads, third) = triad(fifths);
        let initial = heads[1];
        let continuation = Head { bar: 1, ..initial };
        let peer = Head {
            source: 2,
            bar: 1,
            ..initial
        };
        let independent = Head {
            source: 3,
            staff: 2,
            ..initial
        };
        let unchanged = Head {
            source: 4,
            ..initial
        };
        let proposals = BTreeMap::from([(1, third), (2, third), (3, third)]);
        let projected = project_groups(
            &[initial, continuation, peer, independent],
            &proposals,
            &BTreeSet::new(),
        );
        assert_eq!(projected.targets, proposals);
        assert_eq!(
            projected.components,
            vec![BTreeSet::from([1, 2]), BTreeSet::from([3])]
        );

        let blocked = project_groups(
            &[initial, continuation, peer, independent, unchanged],
            &proposals,
            &BTreeSet::new(),
        );
        assert_eq!(blocked.targets, BTreeMap::from([(3, third)]));
        assert_eq!(blocked.components, vec![BTreeSet::from([3])]);
    }

    #[test]
    fn a_spelling_that_would_shift_written_octave_is_declined() {
        let initial = head(0, 48, 0);
        let shifted = pitch_on_letter("B", initial.midi);
        assert_ne!(shifted.2, initial.pitch.2);
        let plan = project_groups(
            &[initial],
            &BTreeMap::from([(initial.source, shifted)]),
            &BTreeSet::new(),
        );
        assert!(plan.targets.is_empty());
        assert!(plan.components.is_empty());
    }

    #[test]
    fn double_requires_overlap_or_direct_resolution() {
        let target = head(0, 67, 5);
        let root = head(1, 63, 5);
        let fifth = head(2, 70, 5);
        let check = |heads: &[Head]| plan_heads(heads, 5, false, 48).targets.get(&0).copied();
        assert_eq!(check(&[target, root, fifth]), Some(("F", 2, 4)));
        let released = Head {
            begin: 0,
            end: 12,
            ..fifth
        };
        assert_eq!(check(&[target, root, released]), None);
        let next = Head {
            begin: 36,
            end: 48,
            ..head(3, 68, 5)
        };
        assert_eq!(check(&[target, next]), Some(("F", 2, 4)));
        assert_eq!(check(&[target, Head { staff: 2, ..next }]), None);
        assert_eq!(
            check(&[
                target,
                next,
                Head {
                    begin: 36,
                    end: 48,
                    ..head(4, 66, 5)
                }
            ]),
            None
        );
        let repeated = Head {
            begin: 48,
            end: 60,
            ..head(5, 67, 5)
        };
        let answers = proposals_for(&original_attacks(&[target, next, repeated]), 5, false, 48);
        assert!(!answers.contains_key(&5));
    }

    #[test]
    fn disagreement_is_independent_of_voice_order_and_duplication() {
        let a = head(0, 67, 5);
        let b = Head {
            staff: 2,
            ..head(1, 67, 5)
        };
        let x = Head {
            begin: 36,
            end: 48,
            ..head(2, 68, 5)
        };
        let y = Head {
            staff: 2,
            begin: 36,
            end: 48,
            ..head(3, 66, 5)
        };
        for h in [[a, b, x, y], [b, a, y, x]] {
            assert!(plan_heads(&h, 5, false, 48).targets.is_empty());
        }
        let copy = Head { source: 4, ..x };
        assert_eq!(
            plan_heads(&[a, x], 5, false, 48).targets,
            plan_heads(&[copy, x, a], 5, false, 48).targets
        );
    }

    #[test]
    fn fallback_preserves_pitch_in_every_mode_and_never_doubles() {
        for k in -7..=7 {
            for midi in 0..=127 {
                if scale(midi, k).is_some() {
                    continue;
                }
                for minor in [true, false] {
                    let h = head(0, midi, k);
                    let (q, r) = Evidence::default().choose(h, k, minor, 12);
                    assert_eq!(r, Reason::Table);
                    assert!(!double(q));
                    assert_eq!(
                        super::super::tonal_spelling::spelling_midi(written(q, midi)),
                        Some(midi)
                    );
                }
            }
        }
        let h = head(0, 60, 4);
        assert_eq!(Evidence::default().choose(h, 4, false, 12).0, 0);
        assert_eq!(Evidence::default().choose(h, 4, true, 12).0, 12);
    }

    #[test]
    fn bound_resolution_crosses_octave_number_without_changing_sound() {
        let h = head(0, 60, 4);
        let target = Head {
            begin: 36,
            end: 48,
            ..head(1, 61, 4)
        };
        assert_eq!(
            plan_heads(&[h, target], 4, false, 48).targets[&0],
            ("B", 1, 3)
        );
    }
}
