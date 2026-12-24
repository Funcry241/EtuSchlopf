//! Secondary inventory reader. A serialized voice label is not a beam ID.
//! Only a whole, time-contiguous chain appearing in the origin AND master
//! can explain a split label. No edges are passed to the production reader.
use super::*;

type Chain = (u8, Vec<Key>);
#[derive(Default)]
struct Chart {
    groups: Map<Chain, Vec<Id>>,
    score: Score,
}

fn chart(doc: &Snapshot<'_>) -> Option<Chart> {
    doc.index().ok()?;
    let score = parse(doc.xml, Map::new(), &[], &mut Some(Local::default())).ok()?;
    let keys = doc
        .heads
        .iter()
        .map(|h| (h.bytes.start, (h.source, h.attack, h.fragment, h.part)))
        .collect::<Map<_, _>>();
    let xml = Document::parse(doc.xml).ok()?;
    let mut groups = Map::new();
    let mut id = 0;
    for measure in xml.descendants().filter(|n| n.has_tag_name("measure")) {
        let mut open = Map::<u8, Vec<(Key, Id)>>::new();
        for n in measure.children().filter(Node::is_element) {
            if matches!(n.tag_name().name(), "backup" | "forward") {
                open.clear()
            }
            if !n.has_tag_name("note") {
                continue;
            }
            id += 1;
            let event = score.event(id);
            if event.chord.is_some() {
                continue;
            }
            let Some(&key) = keys.get(&n.range().start) else {
                open.clear();
                continue;
            };
            if let Some((host,_))=event.grace
                && host==id+1 && groups::attached_grace(event,score.event(host))
                && !n.children().any(|b|b.has_tag_name("beam")) {
                continue;
            }
            if !event.visible || event.grace.is_some() {
                open.clear();
                continue;
            }
            let mut levels = Map::new();
            for beam in n.children().filter(|b| b.has_tag_name("beam")) {
                let k = beam.attribute("number").unwrap_or("1").parse::<u8>().ok()?;
                if levels.insert(k, beam.text()?.trim()).is_some() {
                    return None;
                }
            }
            open.retain(|level, _| levels.contains_key(level));
            for (&level, &edge) in &levels {
                if Marks::hierarchy(level, edge, &levels).is_err() {
                    return None;
                }
                match edge {
                    "begin" => {
                        open.insert(level, vec![(key, id)]);
                    }
                    "continue" | "end" => {
                        let Some(mut pending) = open.remove(&level) else {
                            continue;
                        };
                        let previous = score.event(pending.last()?.1);
                        if previous.staff != event.staff || previous.end != event.at {
                            continue;
                        }
                        pending.push((key, id));
                        if edge == "end" {
                            let (members, ids) = pending.into_iter().unzip();
                            if groups.insert((level, members), ids).is_some() {
                                return None;
                            }
                        } else {
                            open.insert(level, pending);
                        }
                    }
                    _ => {
                        open.remove(&level);
                    }
                }
            }
        }
    }
    Some(Chart { groups, score })
}

fn same(a: &Chart, b: &Chart, chain: &Chain) -> bool {
    let (Some(left), Some(right)) = (a.groups.get(chain), b.groups.get(chain)) else {
        return false;
    };
    left.iter().zip(right).all(|(&x,&y)|{
        let l=a.score.event(x);
        let r=b.score.event(y);
        (l.bar,l.staff,l.at,l.end)==(r.bar,r.staff,r.at,r.end)
        && matches!((&l.kind,&r.kind),(EventKind::Head{midi:x,..},EventKind::Head{midi:y,..}) if x==y)
    })
}

pub(super) fn matched(inputs: &[Result<Snapshot<'_>, String>; 3]) -> [groups::Edges; 3] {
    let mut result = std::array::from_fn(|_| Map::new());
    let [Ok(o), Ok(m), p] = inputs else {
        return result;
    };
    let (Some(a), Some(b)) = (chart(o), chart(m)) else {
        return result;
    };
    let c = p.as_ref().ok().and_then(chart);
    for chain in a.groups.keys() {
        if !same(&a, &b, chain) {
            continue;
        }
        for (slot, source) in [Some(&a), Some(&b), c.as_ref()].into_iter().enumerate() {
            let Some(view) = source.filter(|v| same(&a, v, chain)) else {
                continue;
            };
            let ids = &view.groups[chain];
            // Keep the ordinary lane reader responsible for all single-lane groups.
            if ids
                .iter()
                .all(|id| view.score.event(*id).voice == view.score.event(ids[0]).voice)
            {
                continue;
            }
            for (i, &id) in ids.iter().enumerate() {
                let edge = if i == 0 {
                    ("begin", Vec::new())
                } else if i + 1 == ids.len() {
                    ("end", ids.clone())
                } else {
                    ("continue", Vec::new())
                };
                result[slot].insert((id, chain.0), edge);
            }
        }
    }
    result
}
