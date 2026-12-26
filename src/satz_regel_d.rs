//! Rule D lets the held lowest tone of a beat open the figure above it. Its
//! head keeps the long value on its own stem and receives a second stem in
//! the opposite direction under the beam of the figure. The leading rest of
//! the figure is then no longer needed. Only the print reading changes: no
//! attack, duration, voice or staff is touched and no head is added.
use super::*;

/// Marks the heads and returns the rests which they replace.
pub(in super::super) fn open(p: &mut Plan) -> Result<Set<Id>> {
    let mut drop = Set::new();
    let mut heads = Set::new();
    {
        let doc = document(&p.print_xml)?;
        let notes = doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .collect::<Vec<_>>();
        let note = |e: &Event| e.print_note.and_then(|i| notes.get(i).copied());
        let linked = p
            .links
            .iter()
            .flat_map(|l| l.events.iter().copied())
            .collect::<Set<_>>();
        for e in p.events.iter().filter(|e| pitched(e) && e.visible) {
            // The held value is one whole beat.
            if regel_m::on_beat(p, e.at) != Some(true)
                || p.measures.iter().all(|m| m.end != e.end) && regel_m::on_beat(p, e.end) != Some(true)
            {
                continue;
            }
            // A leading rest of the other voice, or no sign at all.
            let rest = p.events.iter().filter(|r| {
                r.kind == EventKind::Rest
                    && r.visible
                    && r.staff == e.staff
                    && r.bar == e.bar
                    && r.at == e.at
                    && before(r.at, r.end)
            }).collect::<Vec<_>>();
            let gone = match rest[..] {
                [] => None,
                [r] if r.voice != e.voice && !linked.contains(&r.id) && note(r).is_some_and(|n| {
                    n.children().filter(|x| x.is_element()).all(|x| {
                        matches!(x.tag_name().name(), "duration" | "voice" | "type" | "staff" | "rest")
                    })
                }) => Some(r),
                _ => continue,
            };
            let Some(o) = crate::z1::opening(p, e.id, gone.map(|r| r.id)) else {
                continue;
            };
            let next = event(p, o.next);
            if gone.is_some_and(|r| r.end != next.at || r.voice != next.voice) {
                continue;
            }
            // The held stem points away, the figure towards its own side.
            let stem = |e: &Event| note(e).and_then(|n| field(n, "stem").ok());
            if stem(e) != Some("down") || stem(next) != Some("up") {
                continue;
            }
            heads.insert(e.id);
            drop.extend(gone.map(|r| r.id));
        }
    }
    p.shared_stems.2 = heads;
    Ok(drop)
}
