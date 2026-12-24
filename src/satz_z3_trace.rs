//! Sidecar for the immutable scene; does not decide which glyph was intended.
use super::*;
#[derive(Clone, Debug, PartialEq)]
pub enum Origin {
    Supplement {
        kind: ExtraKind,
        anchor: Anchor,
        index: usize,
    },
    Staff {
        staff: usize,
        line: usize,
    },
    Connector,
    Brace,
    Bar {
        bar: Id,
        stroke: usize,
    },
    Local {
        anchor: Anchor,
        index: usize,
        repeat: bool,
        clef: Option<Id>,
    },
    Linked {
        link: Id,
    },
}
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub page: usize,
    pub index: usize,
    pub system: usize,
    pub owners: Vec<Id>,
    pub origin: Origin,
}
pub fn trace_variants(
    p: &Plan,
    m: &Metrics,
    scene: &Scene,
    repeats: &[Anchor],
    variants: &Variants,
) -> Outcome<Vec<Record>> {
    let l = &scene.layout;
    let heavy = frame::styles(p, l)?;
    let mut records = vec![];
    for (page, layer) in scene.pages.iter().enumerate() {
        let mut shared = Map::new();
        for path in layer.paths.iter().filter(|x|x.fill && x.link.is_none() && x.owners.len()>1){
            // Braces may also name a rest first. Their owner set spans both staves.
            if let Some(first)=p.events.iter().find(|e|e.id==path.owners[0] && e.kind==EventKind::Rest)
                && crate::z2::silent_group(p.events.iter(),&path.owners,first) {
                for id in &path.owners {shared.insert(*id,&path.owners);}
            }
        }
        let mut index = 0;
        let mut add = |system: usize, origin: Origin, expected: Option<&Path>| -> Outcome<()> {
            let path = layer
                .paths
                .get(index)
                .ok_or_else(|| bad("fehlender Szenenpfad"))?;
            require(
                expected.is_none_or(|x| x == path),
                "abweichender lokaler Pfad",
            )?;
            records.push(Record {
                page,
                index,
                system,
                owners: path.owners.clone(),
                origin,
            });
            index += 1;
            Ok(())
        };
        for t in l.systems.iter().filter(|t| t.page == page) {
            for staff in 1..=t.staff_mid_y.len() {
                for line in 0..5 {
                    add(t.id, Origin::Staff { staff, line }, None)?;
                }
            }
            add(t.id, Origin::Connector, None)?;
            for &bar in &t.bars {
                for stroke in 0..=usize::from(heavy.contains(&bar)) {
                    add(t.id, Origin::Bar { bar, stroke }, None)?;
                }
            }
        }
        let system = |a: &Anchor| l.systems.get(a.system).ok_or_else(|| bad("Spursystem"));
        for (anchors, repeat) in [(&l.anchors[..], false), (repeats, true)] {
            for &anchor in anchors {
                if system(&anchor)?.page != page {
                    continue;
                }
                let sign = m
                    .signs
                    .iter()
                    .find(|x| x.event == anchor.event)
                    .ok_or_else(|| bad("Spurmetrik"))?;
                let sign = if repeat {
                    variants.get(&(anchor.system, anchor.event)).unwrap_or(sign)
                } else {
                    sign
                };
                for (i, local) in sign.ink.iter().enumerate() {
                    let mut path = local.clone();
                    if let [Command::Move(pin), Command::Move(_), ..]=local.commands.as_slice() {
                        let prior=i.checked_sub(1).and_then(|i| sign.ink.get(i)).ok_or_else(||bad("Fahnenhals"))?;
                        require(local.fill && !prior.fill && prior.link.is_none()
                            && matches!(prior.commands.as_slice(),[Command::Move(_),Command::Line(end)] if end==pin),
                            "Fahnenansatz")?;
                        path.commands.remove(0);
                    }
                    translate(&mut path, anchor.point)?;
                    if let Some(owners)=shared.get(&anchor.event){
                        path.owners.clone_from(owners);
                        if anchor.event!=owners[0]{
                            require(layer.paths.contains(&path),"Pausenpfad")?;
                            continue
                        }
                    }
                    add(
                        anchor.system,
                        Origin::Local {
                            anchor,
                            index: i,
                            repeat,
                            clef: if repeat
                                && p.events.iter().any(|e| {
                                    e.id == anchor.event && matches!(e.kind, EventKind::Key(_))
                                }) {
                                Some(active_clef(p, l, anchor)?)
                            } else {
                                None
                            },
                        },
                        Some(&path),
                    )?;
                }
            }
        }
        for g in &p.links {
            let mut ends = g.events.iter().map(|id| {
                l.anchors
                    .iter()
                    .find(|a| a.event == *id)
                    .map(|a| a.system)
                    .ok_or_else(|| bad("Spuranker"))
            });
            let first = ends.next().ok_or_else(|| bad("leerer Link"))??;
            let last = ends.next_back().transpose()?.unwrap_or(first);
            for t in l
                .systems
                .iter()
                .filter(|t| t.page == page && t.id >= first && t.id <= last)
            {
                add(t.id, Origin::Linked { link: g.id }, None)?;
            }
        }
        if index < layer.paths.len() {
            for t in l
                .systems
                .iter()
                .filter(|t| t.page == page && t.staff_mid_y.len() >= 2)
            {
                let path = layer
                    .paths
                    .get(index)
                    .ok_or_else(|| bad("fehlende Klammer"))?;
                require(
                    path.fill && path.link.is_none() && cover(path)?.0.right < t.bounds.left,
                    "Klammerpfad",
                )?;
                records.push(Record {
                    page,
                    index,
                    system: t.id,
                    owners: path.owners.clone(),
                    origin: Origin::Brace,
                });
                index += 1;
            }
        }
        require(index == layer.paths.len(), "überzählige Pfade")?;
    }
    for row in &records {
        if let Origin::Linked { link } = row.origin {
            let path = &scene.pages[row.page].paths[row.index];
            require(
                path.link == Some(link)
                    && p.links
                        .iter()
                        .any(|g| g.id == link && g.events == path.owners),
                "Spurlink",
            )?;
        }
    }
    Ok(records)
}
