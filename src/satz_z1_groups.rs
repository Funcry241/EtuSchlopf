use super::*;

/// Producer-supplied positive edges, never inferred from geometry.
/// A source split over multiple notes requires a finer receipt and is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeamGroup {
    pub level: u8,
    pub members: Vec<Id>,
}
pub(super) type Edges = Map<(Id, u8), (&'static str, Vec<Id>)>;
pub(super) fn edges(input: &Input, print: bool, groups: &[BeamGroup]) -> Outcome<Edges> {
    let lookup = input
        .bindings
        .iter()
        .map(|b| {
            (
                b.source,
                if print {
                    &b.print_notes
                } else {
                    &b.master_notes
                },
            )
        })
        .collect::<Map<_, _>>();
    let mut result = Map::new();
    for g in groups {
        require(
            (1..=8).contains(&g.level) && g.members.len() >= 2,
            "beam evidence size",
        )?;
        let ids = g
            .members
            .iter()
            .map(|s| {
                let [ordinal] = lookup
                    .get(s)
                    .ok_or_else(|| bad("beam evidence source"))?
                    .as_slice()
                else {
                    return Err(bad("ambiguous split beam member"));
                };
                (*ordinal as Id).checked_add(1).ok_or_else(overflow)
            })
            .collect::<Outcome<Vec<_>>>()?;
        require(ids.windows(2).all(|p| p[0] < p[1]), "beam evidence order")?;
        for (i, &id) in ids.iter().enumerate() {
            let (action, events) = if i == 0 {
                ("begin", vec![])
            } else if i + 1 == ids.len() {
                ("end", ids.clone())
            } else {
                ("continue", vec![])
            };
            require(
                result.insert((id, g.level), (action, events)).is_none(),
                "beam membership twice",
            )?;
        }
    }
    for g in groups.iter().filter(|g| g.level > 1) {
        require(
            groups.iter().any(|parent| {
                parent.level == g.level - 1
                    && parent
                        .members
                        .windows(g.members.len())
                        .any(|x| x == g.members)
            }),
            "secondary group not contained",
        )?;
    }
    Ok(result)
}
pub(super) fn attached_grace(e:&Event,right:&Event)->bool{
    e.visible && e.grace.is_some_and(|(host,_)|host==right.id)
        && e.chord.is_none() && right.chord.is_none() && right.grace.is_none()
        && matches!(e.kind,EventKind::Head{..}) && matches!(right.kind,EventKind::Head{..})
        && (e.bar,e.staff,&e.voice,e.at,e.end)==(right.bar,right.staff,&right.voice,right.at,right.at)
        && projection::before(right.at,right.end)
}
/// Only a chain of explicitly printed rests can fill a positive gap.
/// XML order and rational time must independently agree. Adjacent carriers
/// may still have different lanes when certified by the original owner.
pub(crate) fn beam_rests(events: &[Event], left: &Event, right: &Event) -> Option<Vec<Id>> {
    let a = left.print_note?;
    let b = right.print_note?;
    if events.get(a)?.id != left.id || events.get(b)?.id != right.id {
        return None;
    }
    let mut at = left.end;
    let mut rests = Vec::new();
    for e in events.get(a.checked_add(1)?..b)? {
        if e.staff != left.staff || e.voice != left.voice || e.chord.is_some() {
            continue;
        }
        // An attached grace has its own beam layer and consumes no
        // main-note time. Never use it to bridge even a partial gap.
        if attached_grace(e,right) && left.grace.is_none() && left.end==right.at
            && left.bar==right.bar && left.staff==right.staff {
            continue;
        }
        if e.kind != EventKind::Rest
            || !e.visible
            || e.grace.is_some()
            || left.grace.is_some()
            || right.grace.is_some()
            || left.at == left.end
            || right.at == right.end
            || left.staff != right.staff
            || left.voice != right.voice
            || left.bar != e.bar
            || right.bar != e.bar
            || at != e.at
            || i128::from(e.at.num) * i128::from(e.end.den)
                >= i128::from(e.end.num) * i128::from(e.at.den)
        {
            return None;
        }
        rests.push(e.id);
        at = e.end;
    }
    (at == right.at).then_some(rests)
}

pub(super) fn bind_pair(score: &mut Score, level: u8, left: Id, right: Id) -> Outcome<()> {
    let Some(rests) = beam_rests(&score.events, score.event(left), score.event(right)) else {
        // Only a private partial reading can bind an adopted, neutral movement.
        // It must subsequently prove the earlier rest against BOTH writers.
        if let Some(transit) = &mut score.transit {
            return transit.bind(&score.events, level, left, right);
        }
        return Err(bad("beam time gap"));
    };
    score
        .beam_rests
        .extend(rests.into_iter().map(|r| (level, left, r, right)));
    Ok(())
}

pub(super) fn checked_members(score: &mut Score, level: u8, ids: &[Id]) -> Outcome<()> {
    for pair in ids.windows(2) {
        let a = score.event(pair[0]);
        let b = score.event(pair[1]);
        require(
            a.staff == b.staff && a.bar == b.bar && (a.at == a.end) == (b.at == b.end),
            "noncontiguous original beam",
        )?;
        bind_pair(score, level, pair[0], pair[1])?;
    }
    Ok(())
}

/// Resolve Z2's link keys back to the supplied evidence; never infer missing rows.
pub fn beam_owners(plan: &Plan, groups: &[BeamGroup]) -> Outcome<Map<Id, Vec<Id>>> {
    let mut pending = groups.iter().collect::<Vec<_>>();
    let mut owners = Map::new();
    let events = plan.events.iter().map(|e| (e.id, e)).collect::<Map<_, _>>();
    require(events.len() == plan.events.len(), "duplicate event ID")?;
    let mut seen = Set::new();
    for l in &plan.links {
        require(seen.insert(l.id), "duplicate link ID")?;
        let LinkKind::Beam(level) = l.kind else {
            continue;
        };
        let mut sources = vec![];
        let mut lanes = Set::new();
        for id in &l.events {
            let e = events.get(id).ok_or_else(|| bad("link owner"))?;
            let [s] = e.heads.as_slice() else {
                return Err(bad("ambiguous beam owner"));
            };
            sources.push(*s);
            lanes.insert((e.staff, &e.voice));
        }
        if let Some(i) = pending
            .iter()
            .position(|g| g.level == level && g.members == sources)
        {
            pending.swap_remove(i);
            owners.insert(l.id, sources);
        } else {
            require(lanes.len() == 1, "missing cross-voice evidence")?
        }
    }
    require(pending.is_empty(), "unused group")?;
    Ok(owners)
}
