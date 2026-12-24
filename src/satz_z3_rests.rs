use super::*;
// Geometry was checked against each individual metric first. Fuse only
// identical full glyphs (including dots) at identical anchors.
pub(super) fn share(w: &mut World<'_>) -> Outcome<()> {
    let mut groups = Map::new();
    let mut paths = Map::<Id, Vec<usize>>::new();
    for (i, m) in w.marks.iter().enumerate() {
        let e = w.events[&m.id()];
        if e.kind != EventKind::Rest || m.path.link.is_some() {
            continue;
        }
        paths.entry(e.id).or_default().push(i);
        if m.role == Role::Body {
            let a = w.anchors[&e.id].point;
            groups
                .entry((
                    m.sys,
                    e.bar,
                    e.staff,
                    e.at.num,
                    e.at.den,
                    a.x.to_bits(),
                    a.y.to_bits(),
                ))
                .or_insert_with(Vec::new)
                .push(e.id);
        }
    }
    let mut drop = Set::new();
    for ids in groups.values().filter(|v| v.len() > 1) {
        let first = ids[0];
        require(
            crate::z2::silent_group(w.events.values().copied(), ids, w.events[&first]),
            "Pausenstimmen",
        )?;
        for id in &ids[1..] {
            require(paths[id].len() == paths[&first].len(), "Pausenpunkte")?;
            for (&i, &j) in paths[&first].iter().zip(&paths[id]) {
                let mut other = w.marks[j].path.clone();
                other.owners = vec![first];
                require(w.marks[i].path == other, "Pausenglyphe")?;
                drop.insert(j);
            }
        }
        for &i in &paths[&first] {
            w.marks[i].path.owners.clone_from(ids)
        }
    }
    let mut index = 0;
    w.marks.retain(|_| {
        index += 1;
        !drop.contains(&(index - 1))
    });
    Ok(())
}
