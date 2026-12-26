//! One head may carry two values. The lowest tone of a beat is held and at
//! the same time opens the beamed figure above it. Both roles are read from
//! the plan alone: neither work, bar, pitch, voice number nor hand decides.
use super::*;

/// A second stem on a held head and the beam which it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Opening {
    /// Primary beam of the figure.
    pub beam: Id,
    /// First chord of the figure after the held head.
    pub next: Id,
    /// Beam levels of the opening value and of the first chord.
    pub levels: u8,
    pub joined: u8,
}
fn span(a: Time, b: Time) -> Option<(i128, i128)> {
    let num = i128::from(b.num) * i128::from(a.den) - i128::from(a.num) * i128::from(b.den);
    let den = i128::from(a.den) * i128::from(b.den);
    (num > 0).then_some((num, den))
}
/// Levels of an undotted value below a quarter note.
fn levels(a: Time, b: Time) -> Option<u8> {
    let (num, den) = span(a, b)?;
    (1..=3u8).find(|k| num << *k == den)
}
fn sounding(e: &Event) -> bool {
    e.visible && e.grace.is_none() && matches!(e.kind, EventKind::Head { .. })
}
fn step(w: &str) -> Option<i32> {
    let mut c = w.chars();
    let i = "CDEFGAB".find(c.next()?)?;
    Some(i32::try_from(i).ok()? + 7 * i32::try_from(c.next_back()?.to_digit(10)?).ok()?)
}
fn pitch(e: &Event) -> Option<u8> {
    match e.kind {
        EventKind::Head { midi, .. } => Some(midi),
        _ => None,
    }
}
/// The figure opened by this head. Every condition must hold, there is no
/// ranking and no second choice. A rest which is about to retire is not read.
pub(crate) fn opening(p: &Plan, head: Id, retired: Option<Id>) -> Option<Opening> {
    let before = projection::before;
    let e = p.events.iter().find(|e| e.id == head)?;
    let low = pitch(e)?;
    // One struck head, longer than its figure's pulse and drawn in black.
    if !sounding(e)
        || e.chord.is_some()
        || p.events.iter().any(|x| x.chord == Some(head))
        || p.links.iter().any(|l| l.events.contains(&head))
        || !span(e.at, e.end).is_some_and(|(n, d)| n >= d && n < 2 * d)
    {
        return None;
    }
    // Nothing at all sounds below it as long as it is held.
    let meets = |x: &Event| before(x.at, e.end) && before(e.at, x.end);
    if p
        .events
        .iter()
        .any(|x| x.id != head && sounding(x) && meets(x) && pitch(x).is_none_or(|v| v <= low))
    {
        return None;
    }
    // One stem spans the group. Beyond two octaves its foot would no longer be
    // seen as part of the figure, and the rest is the clearer sign.
    let written = |x: &Event| match &x.kind {
        EventKind::Head { written, .. } => step(written),
        _ => None,
    };
    // Exactly one other voice shares the staff.
    let row = p
        .events
        .iter()
        .filter(|x| {
            x.id != head
                && Some(x.id) != retired
                && x.bar == e.bar
                && x.staff == e.staff
                && x.visible
                && matches!(x.kind, EventKind::Head { .. } | EventKind::Rest)
                && (meets(x) || x.grace.is_some() && !before(x.at, e.at) && !before(e.end, x.at))
        })
        .collect::<Vec<_>>();
    let voice = &row.first()?.voice;
    if *voice == e.voice || row.iter().any(|x| x.voice != *voice || !sounding(x)) {
        return None;
    }
    let floor = written(e)?;
    if row.iter().any(|x| written(x).is_none_or(|s| s - floor > 14 || s <= floor)) {
        return None;
    }
    let mut roots = row.iter().filter(|x| x.chord.is_none()).copied().collect::<Vec<_>>();
    roots.sort_by(|a, b| before(b.at, a.at).cmp(&before(a.at, b.at)));
    let next = *roots.first()?;
    // It fills the held value without a hole to its very end.
    if !before(e.at, next.at)
        || roots.windows(2).any(|w| w[0].end != w[1].at)
        || roots.last()?.end != e.end
    {
        return None;
    }
    let ids = roots.iter().map(|x| x.id).collect::<Vec<_>>();
    let mut beams = p
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Beam(1) && l.events.contains(&next.id));
    let beam = beams.next()?;
    if beams.next().is_some() || beam.events != ids {
        return None;
    }
    // The missing value is a plain one and no longer than its neighbour, so
    // that the beam runs on without a new subdivision.
    let count = levels(e.at, next.at)?;
    let (a, b) = (span(e.at, next.at)?, span(next.at, next.end)?);
    if a.0 * b.1 > b.0 * a.1 {
        return None;
    }
    if p.links.iter().any(|l| {
        matches!(&l.kind, LinkKind::Other(k) if k.starts_with("hook:")) && l.events.contains(&next.id)
            || matches!(l.kind, LinkKind::Tuplet(..)) && l.events.iter().any(|id| ids.contains(id))
    }) {
        return None;
    }
    let joined = p
        .links
        .iter()
        .filter_map(|l| match l.kind {
            LinkKind::Beam(k) if l.events.first() == Some(&next.id) => Some(k),
            _ => None,
        })
        .max()?;
    (joined <= count).then_some(Opening { beam: beam.id, next: next.id, levels: count, joined })
}
