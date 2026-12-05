use super::{MidiKeySignature, MidiSeedRhythmicCourses, written_seed_pitch};
use crate::model::key_spelling::{diatonic_spelling, natural_pitch_class};
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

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
}

/// Called on the bound pre-seal occurrence inventory. The key is the
/// already established opening signature, regardless of how it was obtained.
pub(super) fn planned_spellings(
    seed: &MidiSeedRhythmicCourses,
    fifths: i32,
) -> Result<ChromaticSpellingPlan> {
    ensure!(
        (-7..=7).contains(&fifths),
        "Invalid bound Seed key signature"
    );
    let key = Some(MidiKeySignature {
        fifths: i8::try_from(fifths)?,
        minor: false,
    });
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
        heads.push(Head {
            source,
            staff,
            bar,
            begin: emitted.interval.start,
            end: emitted.interval.end,
            midi: original.midi,
            pitch: written_seed_pitch(original.midi, key),
            tie_start: planned.tie_start,
            tie_stop: planned.tie_stop,
        });
    }
    Ok(plan_heads(&heads, fifths))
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

fn pitch_on_letter(step: &'static str, midi: i32) -> SeedPitch {
    let delta = midi - natural_pitch_class(step).expect("known pitch letter");
    let alter = (delta + 6).rem_euclid(12) - 6;
    (step, alter, (delta - alter).div_euclid(12) - 1)
}

fn third_of_sounding_triad(target: &Attack, attacks: &[Attack], fifths: i32) -> Option<SeedPitch> {
    let head = target.first;
    if !target.bound || head.begin >= target.end || diatonic_spelling(fifths, head.midi).is_some() {
        return None;
    }
    let root_midi = head.midi - 4;
    let (root_step, root_alter) = diatonic_spelling(fifths, root_midi)?;
    let root_index = STEPS.iter().position(|&step| step == root_step)?;
    let fifth_midi = root_midi + 7;
    let (fifth_step, fifth_alter, _) = pitch_on_letter(STEPS[(root_index + 4) % 7], fifth_midi);
    let third = pitch_on_letter(STEPS[(root_index + 2) % 7], head.midi);
    if third.1.abs() > 1 || third == head.pitch {
        return None;
    }

    // At the original onset, a released tone and a zero-duration ornament
    // contribute no chord evidence. Duplicated chord tones have to agree.
    let root_class = root_midi.rem_euclid(12);
    let fifth_class = fifth_midi.rem_euclid(12);
    let third_class = head.pitch_class();
    let triad = (1_u16 << root_class) | (1 << third_class) | (1 << fifth_class);
    let mut sounding = 0_u16;
    for attack in attacks
        .iter()
        .filter(|attack| attack.first.begin <= head.begin && head.begin < attack.end)
    {
        let witness = attack.first;
        if !attack.bound {
            return None;
        }
        let pitch_class = witness.pitch_class();
        let spelling = (witness.pitch.0, witness.pitch.1);
        match pitch_class {
            pc if pc == root_class && spelling == (root_step, root_alter) => {}
            pc if pc == fifth_class && spelling == (fifth_step, fifth_alter) => {}
            pc if pc == third_class => {}
            _ => return None,
        }
        sounding |= 1 << pitch_class;
    }
    (sounding == triad).then_some(third)
}

#[derive(Default)]
struct ProjectedSite {
    spellings: BTreeSet<(&'static str, i32)>,
    changed_sources: BTreeSet<usize>,
}

fn project_groups(heads: &[Head], proposals: &BTreeMap<usize, SeedPitch>) -> ChromaticSpellingPlan {
    let mut sites = BTreeMap::<SpellingSite, ProjectedSite>::new();
    let mut touched = BTreeMap::<usize, BTreeSet<SpellingSite>>::new();
    let mut octave_changes = BTreeSet::new();
    for &head in heads {
        let site = head.site();
        let projected = sites.entry(site).or_default();
        let pitch = if let Some(&proposal) = proposals.get(&head.source) {
            projected.changed_sources.insert(head.source);
            touched.entry(head.source).or_default().insert(site);
            if proposal.2 != head.pitch.2 {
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

fn plan_heads(heads: &[Head], fifths: i32) -> ChromaticSpellingPlan {
    let attacks = original_attacks(heads);
    let proposals = attacks
        .iter()
        .filter_map(|attack| {
            third_of_sounding_triad(attack, &attacks, fifths)
                .map(|pitch| (attack.first.source, pitch))
        })
        .collect::<BTreeMap<_, _>>();
    project_groups(heads, &proposals)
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
            let plan = plan_heads(&heads, fifths);
            assert_eq!(plan.targets, BTreeMap::from([(1, third)]));
            assert_eq!(plan.components, vec![BTreeSet::from([1])]);
        }
    }

    #[test]
    fn released_missing_and_unbound_witnesses_grant_no_third() {
        let fifths = 0;
        let (heads, _) = triad(fifths);
        let mut released = heads;
        released[0].begin = 0;
        released[0].end = released[1].begin;
        assert!(plan_heads(&released, fifths).targets.is_empty());
        assert!(plan_heads(&heads[..2], fifths).targets.is_empty());
        let mut unbound = heads;
        unbound[2].tie_stop = true;
        assert!(plan_heads(&unbound, fifths).targets.is_empty());
        let mut with_seventh = heads.to_vec();
        with_seventh.push(head(3, heads[0].midi + 10, fifths));
        assert!(plan_heads(&with_seventh, fifths).targets.is_empty());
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
        let projected = project_groups(&[initial, continuation, peer, independent], &proposals);
        assert_eq!(projected.targets, proposals);
        assert_eq!(
            projected.components,
            vec![BTreeSet::from([1, 2]), BTreeSet::from([3])]
        );

        let blocked = project_groups(
            &[initial, continuation, peer, independent, unchanged],
            &proposals,
        );
        assert_eq!(blocked.targets, BTreeMap::from([(3, third)]));
        assert_eq!(blocked.components, vec![BTreeSet::from([3])]);
    }

    #[test]
    fn a_spelling_that_would_shift_written_octave_is_declined() {
        let initial = head(0, 48, 0);
        let shifted = pitch_on_letter("B", initial.midi);
        assert_ne!(shifted.2, initial.pitch.2);
        let plan = project_groups(&[initial], &BTreeMap::from([(initial.source, shifted)]));
        assert!(plan.targets.is_empty());
        assert!(plan.components.is_empty());
    }
}
