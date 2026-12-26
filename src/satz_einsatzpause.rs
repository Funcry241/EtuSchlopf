//! A leading rest may borrow the onset of a separately countable beamed
//! voice on the other staff. This is a terminal projection of a verified
//! engraving. No rest, including another candidate, can be a time witness.
use super::*;
#[path = "satz_pausenlage.rs"]
mod lage;

fn before(a: Time, b: Time) -> bool {
    i128::from(a.num) * i128::from(b.den) < i128::from(b.num) * i128::from(a.den)
}

struct Evidence<'a> {
    anchors: Map<Id, &'a Anchor>,
    blocked: Set<Id>,
    beams: Vec<&'a [Id]>,
    notes: Vec<roxmltree::Node<'a, 'a>>,
}
impl Evidence<'_> {
    fn aligned(&self, a: &Event, b: &Event) -> bool {
        self.anchors
            .get(&a.id)
            .zip(self.anchors.get(&b.id))
            .is_some_and(|(x, y)| x.system == y.system && x.point.x == y.point.x)
    }
    fn plain(&self, r: &Event) -> bool {
        r.print_note
            .and_then(|i| self.notes.get(i))
            .is_some_and(|n| {
                n.children().any(|x| x.has_tag_name("rest"))
                    && n.children()
                        .filter(|x| x.is_element())
                        .all(|x| match x.tag_name().name() {
                            "duration" | "voice" | "type" | "staff" => true,
                            "rest" => {
                                x.attributes().len() == 0
                                    && x.children().filter(|c| c.is_element()).all(|c| {
                                        matches!(
                                            c.tag_name().name(),
                                            "display-step" | "display-octave"
                                        )
                                    })
                            }
                            _ => false,
                        })
            })
    }
    fn guide(&self, row: &[&Event], start: Time, r: &Event, entry: &Event, g: &Event) -> bool {
        if g.staff == r.staff
            || g.at != entry.at
            || self.blocked.contains(&g.id)
            || !self.aligned(g, entry)
        {
            return false;
        }
        let mut chain: Vec<_> = row
            .iter()
            .copied()
            .filter(|e| e.staff == g.staff && e.voice == g.voice && !before(g.at, e.at))
            .collect();
        chain.sort_by(|a, b| {
            (i128::from(a.at.num) * i128::from(b.at.den))
                .cmp(&(i128::from(b.at.num) * i128::from(a.at.den)))
        });
        let mut at = start;
        let mut first = None;
        for (i, e) in chain.iter().enumerate() {
            if e.at != at
                || e.kind == EventKind::Rest
                || !before(e.at, e.end)
                || !self.anchors.contains_key(&e.id)
                || e.print_note
                    .and_then(|n| self.notes.get(n))
                    .is_none_or(|n| n.children().any(|c| c.has_tag_name("time-modification")))
            {
                return false;
            }
            if e.at == r.at && self.aligned(r, e) {
                first = Some(i);
            }
            at = e.end;
        }
        let Some(i) = first else { return false };
        // Every subdivision between the two matching columns belongs to one beam.
        let span = &chain[i..];
        self.beams.iter().any(|ids| {
            ids.windows(span.len())
                .any(|w| w.iter().copied().eq(span.iter().map(|e| e.id)))
        })
    }
    fn allows(&self, row: &[&Event], start: Time, r: &Event) -> bool {
        if self.blocked.contains(&r.id) || !self.plain(r) || !before(r.at, r.end) {
            return false;
        }
        let own = || row.iter().copied().filter(|e| e.staff == r.staff);
        if own().any(|e| e.voice == r.voice && before(e.at, r.at)) {
            return false;
        }
        let Some(t) =
            own().find(|e| e.voice == r.voice && e.at == r.end && e.kind != EventKind::Rest)
        else {
            return false;
        };
        if self.blocked.contains(&t.id) {
            return false;
        }
        // Preserve the first local cue of staggered entries. Equal rests stay.
        if own().any(|e| {
            e.id != r.id && e.at == r.at && e.kind == EventKind::Rest && !before(e.end, r.end)
        }) {
            return false;
        }
        if !own().any(|e| {
            e.at == r.at
                && e.kind != EventKind::Rest
                && e.voice != r.voice
                && before(r.end, e.end)
                && self.aligned(e, r)
        }) {
            return false;
        }
        // Do not read a displaced head from another time as part of this column.
        let Some(a) = self.anchors.get(&t.id) else {
            return false;
        };
        let width = |e: &Event| {
            if e.print_note
                .and_then(|i| self.notes.get(i))
                .is_some_and(|n| {
                    n.children()
                        .any(|c| c.has_tag_name("type") && c.text() == Some("whole"))
                })
            {
                1.688
            } else {
                1.18
            }
        };
        if row.iter().any(|e| {
            e.kind != EventKind::Rest
                && e.at != t.at
                && self.anchors.get(&e.id).is_none_or(|b| {
                    b.point.x < a.point.x + width(t) && a.point.x < b.point.x + width(e)
                })
        }) {
            return false;
        }
        row.iter().any(|g| self.guide(row, start, r, t, g))
    }
}

fn candidates(p: &Plan, s: &Scene) -> Result<Set<Id>> {
    let doc = document(&p.print_xml)?;
    let mut ev = Evidence {
        anchors: s.layout.anchors.iter().map(|a| (a.event, a)).collect(),
        blocked: Set::new(),
        beams: vec![],
        notes: doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .collect(),
    };
    let mut bars: Map<Id, Vec<&Event>> = Map::new();
    let mut rests = Set::new();
    for e in p.events.iter().filter(|e| {
        e.visible
            && e.grace.is_none()
            && e.chord.is_none()
            && matches!(e.kind, EventKind::Rest | EventKind::Head { .. })
    }) {
        bars.entry(e.bar).or_default().push(e);
        if e.kind == EventKind::Rest {
            rests.insert(e.id);
        }
    }
    for l in &p.links {
        if l.kind == LinkKind::Beam(1) {
            ev.beams.push(&l.events);
        }
        ev.blocked.extend(l.events.iter().copied().filter(|id| {
            rests.contains(id) || matches!(l.kind, LinkKind::Tie | LinkKind::Tuplet(..))
        }));
    }
    let mut selected = Set::new();
    for bar in &p.measures {
        let Some(row) = bars.get(&bar.id) else {
            continue;
        };
        for r in row.iter().filter(|r| r.kind == EventKind::Rest) {
            if ev.allows(row, bar.start, r) {
                selected.insert(r.id);
            }
        }
    }
    Ok(selected)
}

// Only a single, private, filled glyph can disappear. Shared rests, ledger
// strokes, dots and ornaments are indivisible and remain as originally set.
fn removable(s: &Scene, ids: &Set<Id>) -> Set<Id> {
    let mut found = Set::new();
    let mut reject = Set::new();
    for path in s.pages.iter().flat_map(|p| &p.paths) {
        // A staff line may list every event of its system as owner.
        // Such paths are never eligible, nor do they identify a glyph.
        let [id] = path.owners.as_slice() else {
            continue;
        };
        if ids.contains(id)
            && (path.link.is_some() || !path.fill || path.stroke_sp.is_some() || !found.insert(*id))
        {
            reject.insert(*id);
        }
    }
    found.retain(|id| !reject.contains(id));
    found
}

fn check(old: &Scene, new: &Scene, ids: &Set<Id>) -> Result<()> {
    ensure!(
        old.layout == new.layout && old.pages.len() == new.pages.len(),
        "Einsatzpause: Layout"
    );
    let mut left = ids.clone();
    for (a, b) in old.pages.iter().zip(&new.pages) {
        let mut paths = b.paths.iter();
        for path in &a.paths {
            if let [id] = path.owners.as_slice()
                && ids.contains(id)
            {
                ensure!(
                    left.remove(id) && path.fill && path.stroke_sp.is_none() && path.link.is_none(),
                    "Einsatzpause: Zeichenzuordnung"
                );
            } else {
                ensure!(paths.next() == Some(path), "Einsatzpause: fremde Änderung");
            }
        }
        ensure!(paths.next().is_none(), "Einsatzpause: Zusatzpfad");
    }
    ensure!(left.is_empty(), "Einsatzpause: Zeichen fehlt");
    Ok(())
}

pub(super) fn finish(mut sheet: Sheet, p: &Plan, mut info: String) -> Result<(Sheet, String)> {
    let q = &mut sheet.prepared;
    let original = q.scene();
    let eligible = candidates(p, original)?;
    let ids = removable(original, &eligible);
    if !ids.is_empty() {
        let mut scene = original.clone();
        for page in &mut scene.pages {
            page.paths
                .retain(|path| !matches!(path.owners.as_slice(),[id] if ids.contains(id)));
        }
        check(original, &scene, &ids)?;
        sheet.rests = sheet
            .rests
            .checked_sub(ids.len())
            .context("Einsatzpause: Anzahl")?;
        q.snapshot = z6::snapshot(p, &scene, q.style());
        q.scene = scene.into();
    }
    info.push_str(&format!(" Einsatzpausen={}", ids.len()));
    let shifted = lage::apply(p, q, &ids)?;
    info.push_str(&format!(" Pausenlage={shifted}"));
    let gap = q.style().gap_sp;
    let count = crate::z3::compact_attacks(p, std::sync::Arc::make_mut(&mut q.scene), gap).map_err(error)?;
    if count > 0 {
        q.snapshot = z6::snapshot(p, q.scene(), q.style());
    }
    info.push_str(&format!(" Kopfversatz={count}"));
    Ok((sheet, info))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(n: i64) -> Time {
        Time::new(n, 4).unwrap()
    }

    fn ink(owners: &[Id]) -> Path {
        Path {
            owners: owners.to_vec(),
            link: None,
            commands: vec![Command::Move(Point { x: 0., y: 0. }), Command::Close],
            rgb: [0; 3],
            fill: true,
            stroke_sp: None,
        }
    }

    fn example() -> (Plan, Scene) {
        let mut events = vec![];
        let mut anchors = vec![];
        let mut xml = String::from("<score>");
        // A held tone, two staggered entrances and a separately timed beam.
        for (voice, staff, a, b, rest) in [
            ("bass", 2, 0, 4, false),
            ("early", 2, 0, 1, true),
            ("early", 2, 1, 2, false),
            ("late", 2, 0, 2, true),
            ("late", 2, 2, 4, false),
            ("guide", 1, 0, 1, false),
            ("guide", 1, 1, 2, false),
            ("guide", 1, 2, 3, false),
        ] {
            let id = events.len() as Id + 1;
            let kind = if rest {
                xml.push_str("<note><rest/></note>");
                EventKind::Rest
            } else {
                xml.push_str("<note><pitch/></note>");
                EventKind::Head {
                    midi: 60,
                    written: "C4".into(),
                }
            };
            events.push(Event {
                id,
                heads: vec![],
                bar: 77,
                staff,
                voice: voice.into(),
                at: t(a),
                end: t(b),
                kind,
                print_note: Some(events.len()),
                visible: true,
                grace: None,
                chord: None,
            });
            anchors.push(Anchor {
                event: id,
                system: 0,
                point: Point {
                    x: a as f64 * 3.,
                    y: f64::from(staff) * 10.,
                },
            });
        }
        xml.push_str("</score>");
        let p = Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            measures: vec![Bar {
                id: 77,
                start: t(0),
                end: t(4),
            }],
            events,
            links: vec![Link {
                id: 10,
                kind: LinkKind::Beam(1),
                events: vec![6, 7, 8],
            }],
            warnings: vec![],
            master_xml: xml.clone(),
            print_xml: xml,
        };
        let scene = Scene {
            layout: Layout {
                systems: vec![],
                anchors,
            },
            pages: vec![Page {
                paths: vec![ink(&[1, 2, 4]), ink(&[2]), ink(&[4]), ink(&[5])],
            }],
        };
        (p, scene)
    }
    fn retained(change: impl FnOnce(&mut Plan, &mut Scene)) {
        let (mut p, mut s) = example();
        change(&mut p, &mut s);
        assert!(candidates(&p, &s).unwrap().is_empty());
    }
    #[test]
    fn only_later_entry_borrows_a_counted_column() {
        let (mut p, mut s) = example();
        assert_eq!(candidates(&p, &s).unwrap(), Set::from([4]));
        // Isolated entrance, arbitrary pitch, other staff, rescaled durations.
        p.events[1].visible = false;
        p.events[2].visible = false;
        for e in &mut p.events {
            e.staff = 3 - e.staff;
            e.at = Time::new(e.at.num, e.at.den * 2).unwrap();
            e.end = Time::new(e.end.num, e.end.den * 2).unwrap();
            if let EventKind::Head { midi, .. } = &mut e.kind {
                *midi += 5;
            }
        }
        p.measures[0].end = t(2);
        for a in &mut s.layout.anchors {
            a.point.y = 30. - a.point.y;
        }
        assert_eq!(candidates(&p, &s).unwrap(), Set::from([4]));
    }
    #[test]
    fn no_midpoint_or_displaced_column_can_supply_time() {
        retained(|_, s| s.layout.anchors[7].point.x += 0.5);
        retained(|_, s| s.layout.anchors[7].system = 1);
        retained(|_, s| s.layout.anchors[5].point.x += 0.5);
        retained(|_, s| s.layout.anchors[6].point.x = 5.5);
        retained(|p, _| p.events[7].at = t(3));
        retained(|p, _| p.events[7].visible = false);
    }
    #[test]
    fn time_must_come_from_a_continuous_independent_voice() {
        retained(|p, _| p.links.clear());
        retained(|p, _| p.links[0].events = vec![6, 8]);
        retained(|p, _| p.events[6].at = Time::new(3, 8).unwrap());
        retained(|p, _| p.events[6].kind = EventKind::Rest);
        retained(|p, _| p.events[6].voice = "other".into());
        retained(|p, _| p.events[6].grace = Some((8, 1)));
        retained(|p, _| p.events[7].staff = 2);
    }
    #[test]
    fn no_hidden_silence_or_competing_entry() {
        retained(|p, _| p.events[0].end = t(2));
        retained(|p, _| p.events[0].visible = false);
        retained(|p, _| p.events[1].end = t(2));
        retained(|p, _| p.events[4].at = t(3));
        // Moving one rest to a later column leaves the other one isolated.
        // Its independently aligned entry can still be counted.
        let (mut p, mut s) = example();
        p.events[3].at = t(1);
        s.layout.anchors[3].point.x = 3.;
        assert_eq!(candidates(&p, &s).unwrap(), Set::from([2]));
    }
    #[test]
    fn protect_attachments_and_internal_rests() {
        for (kind, id) in [
            (LinkKind::Tuplet(3, 2), 8),
            (LinkKind::Tie, 5),
            (LinkKind::Slur, 4),
        ] {
            retained(|p, _| {
                p.links.push(Link {
                    id: 11,
                    kind,
                    events: vec![id],
                })
            });
        }
        retained(|p, _| p.print_xml = p.print_xml.replace("<rest/>", "<rest/><dot/>"));
        retained(|p, _| {
            p.events.push(Event {
                id: 20,
                at: t(-1),
                end: t(0),
                voice: "late".into(),
                ..p.events[0].clone()
            });
        });
    }
    #[test]
    fn shared_ink_or_extra_stroke_is_never_retired() {
        let (_, mut s) = example();
        let ids = Set::from([4]);
        assert_eq!(removable(&s, &ids), ids);
        s.pages[0].paths[2].owners.push(7);
        assert!(removable(&s, &ids).is_empty());
        s.pages[0].paths[2] = ink(&[4]);
        s.pages[0].paths.push(ink(&[4]));
        assert!(removable(&s, &ids).is_empty());
        s.pages[0].paths.pop();
        s.pages[0].paths[2].link = Some(7);
        assert!(removable(&s, &ids).is_empty());
    }
    #[test]
    fn projection_protects_every_other_path_and_anchor() {
        let (_, s) = example();
        let ids = Set::from([4]);
        let mut after = s.clone();
        after.pages[0].paths.remove(2);
        check(&s, &after, &ids).unwrap();
        assert!(check(&s, &s, &ids).is_err());
        let mut wrong = after.clone();
        wrong.pages[0].paths.remove(1);
        assert!(check(&s, &wrong, &ids).is_err());
        wrong = after.clone();
        wrong.pages[0].paths.swap(0, 1);
        assert!(check(&s, &wrong, &ids).is_err());
        after.layout.anchors[0].point.x += 0.01;
        assert!(check(&s, &after, &ids).is_err());
    }
}
