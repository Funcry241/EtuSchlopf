//! Read the head of every fragment in an already bound occurrence, including
//! its continuations. These are printed intervals, not a proof of sounding ties.
use super::{Binding, PitchedFragment, Slot, Strike, location, ticks};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

#[derive(Default)]
pub(super) struct Sequence<'a> {
    pub(super) first: Option<(Slot, bool)>,
    fragments: Vec<&'a PitchedFragment>,
}

type Groups<'a> = BTreeMap<usize, Sequence<'a>>;

pub(super) fn bind<'a>(
    notes: &'a [PitchedFragment],
    spans: &[Binding],
    active: &BTreeSet<usize>,
) -> Option<Groups<'a>> {
    let mut owners = BTreeMap::new();
    for (source, span) in spans {
        if !active.contains(source)
            || span.is_empty()
            || owners.insert((span.start, span.end), *source).is_some()
        {
            return None;
        }
    }
    let mut groups = Groups::new();
    for note in notes {
        let id = owners.remove(&note.span)?;
        let group = groups.entry(id).or_default();
        if !note.continuation
            && group
                .first
                .replace((location(note)?, note.head_visible))
                .is_some()
        {
            return None;
        }
        group.fragments.push(note);
    }
    // Never infer an identity from a time and key. A document may omit
    // entire groups, but every fragment actually present must be bound.
    owners.is_empty().then_some(groups)
}

impl Sequence<'_> {
    fn read(&self) -> Option<(Slot, i64, String)> {
        let (first, _) = self.first?;
        let mut parts = self
            .fragments
            .iter()
            .map(|n| Some((location(n)?, *n)))
            .collect::<Option<Vec<_>>>()?;
        parts.sort_unstable_by_key(|(slot, _)| slot.0);
        let part = parts.first()?.1.part;
        let mut end = first.0;
        let mut heads = String::new();
        for (i, ((at, key), n)) in parts.into_iter().enumerate() {
            let duration = ticks(n.duration)?;
            if n.part != part
                || n.continuation != (i > 0)
                || at != end
                || key != first.1
                || duration <= 0
            {
                return None;
            }
            end = at.checked_add(duration)?;
            heads.push(if n.head_visible { '1' } else { '0' });
        }
        Some((first, end, heads))
    }
}

pub(super) fn append(
    out: &mut String,
    name: &str,
    groups: Option<&Groups<'_>>,
    notes: &[Strike],
    active: usize,
) {
    let Some(groups) = groups else {
        let _ = writeln!(
            out,
            "AttackSequences {name} unavailable reason=no_complete_fragment_binding"
        );
        return;
    };
    let (mut visible, mut hidden, mut mixed, mut unresolved) = (0, 0, 0, 0);
    let (mut earlier, mut later, mut other) = (0, 0, 0);
    for (&id, group) in groups {
        let source = notes[id];
        let Some((first, end, heads)) = group.read() else {
            unresolved += 1;
            let _ = writeln!(
                out,
                "AttackSequence {name} source={id} unresolved fragments={}",
                group.fragments.len()
            );
            continue;
        };
        let status = if heads.len() == 1 {
            "single"
        } else if !heads.contains('0') {
            visible += 1;
            "visible"
        } else if !heads.contains('1') {
            hidden += 1;
            "hidden"
        } else {
            mixed += 1;
            "mixed"
        };
        let timing = if first != source.slot() {
            other += 1;
            "other_attack"
        } else if end < source.end {
            earlier += 1;
            "earlier"
        } else if end > source.end {
            later += 1;
            "later"
        } else {
            "equal"
        };
        if heads.len() > 1 || timing != "equal" {
            let _ = writeln!(
                out,
                "AttackSequence {name} source={id} heads={heads} end={end} {status} at={} key={} source_at={} source_key={} source_end={} printed_end={timing}",
                first.0, first.1, source.at, source.pitch, source.end
            );
        }
    }
    let _ = writeln!(
        out,
        "AttackSequences {name} groups={} absent={} unresolved={unresolved} multipart={} visible={visible} hidden={hidden} mixed={mixed} earlier={earlier} later={later} other_attack={other} sounding_ties=not_checked",
        groups.len(),
        active - groups.len(),
        visible + hidden + mixed
    );
}
