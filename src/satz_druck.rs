//! Calculate a fixed A4 print candidate. No I/O and no permission to publish.
//! Coverage and physical proof remain separate from the ability to draw.
use crate::{vertrag::*, z1, z2, z3, z4, z5, z5_gesamt as framed, z6};
use std::collections::BTreeMap;
#[path = "satz_druck_brace.rs"]
mod brace;
#[path = "satz_druck_budget.rs"]
mod budget;
#[path = "satz_druck_transport.rs"]
pub mod transport;
#[path = "satz_druck_pdf.rs"]
mod pdf;
#[path = "satz_druck_zulassung.rs"]
pub mod zulassung;

pub struct Prepared {
    scene: std::sync::Arc<Scene>,
    style: Style,
    audit: Audit,
    snapshot: Vec<u8>,
}
impl Prepared {
    pub fn scene(&self) -> &Scene {
        &self.scene
    }
    pub fn style(&self) -> &Style {
        &self.style
    }
    pub fn audit(&self) -> &Audit {
        &self.audit
    }
    pub fn snapshot(&self) -> &[u8] {
        &self.snapshot
    }
    pub fn shared_scene(&self) -> std::sync::Arc<Scene> {
        self.scene.clone()
    }
}

fn label_metric(id: Id, text: &str, em: f64, kind: z5::ExtraKind, width: f64) -> Outcome<Metric> {
    let face = match kind {
        z5::ExtraKind::PageNumber => z2::Face::Bold,
        z5::ExtraKind::BarNumber => z2::Face::Italic,
        z5::ExtraKind::Instrument | z5::ExtraKind::Title => z2::Face::Regular,
        z5::ExtraKind::Courtesy => return Err(Stop::Invalid("courtesy label".into())),
    };
    let (metric, glyphs) = if kind == z5::ExtraKind::Title {
        z2::title_face(id, text, em, width)?
    } else {
        z2::label_face(id, text, em, face)?
    };
    if glyphs.is_empty() || glyphs.iter().any(|g| g.face != face) {
        return Err(Stop::Missing("label face"));
    }
    Ok(metric)
}

fn labels(names: BTreeMap<Id, String>, records: &[z3::Record]) -> Outcome<Vec<z4::LabelBinding>> {
    names.into_iter().map(|(event, text)| {
        let mut group = records.iter().filter(|r| matches!(r.origin,
            z3::Origin::Supplement{anchor,..} if anchor.event == event));
        let r = group.next().ok_or(Stop::Missing("label trace"))?;
        let z3::Origin::Supplement{kind, anchor,..} = r.origin else {
            return Err(Stop::Missing("label anchor"));
        };
        let role = match kind {
            z3::ExtraKind::Instrument => z4::LabelRole::Instrument,
            z3::ExtraKind::Title => z4::LabelRole::Title,
            z3::ExtraKind::BarNumber => z4::LabelRole::BarNumber,
            z3::ExtraKind::PageNumber => z4::LabelRole::PageNumber,
            z3::ExtraKind::Courtesy => return Err(Stop::Invalid("courtesy text".into())),
        };
        let mut paths = vec![r.index];
        for other in group {
            if other.page != r.page || other.system != r.system
                || !matches!(other.origin, z3::Origin::Supplement {kind:k,anchor:a,..} if k == kind && a == anchor) {
                return Err(Stop::Invalid("label spans different anchors".into()));
            }
            paths.push(other.index);
        }
        Ok(z4::LabelBinding{event,system:r.system,page:r.page,role,text,point:anchor.point,paths})
    }).collect()
}

fn brace_clearance(s: &Scene, trace: &[z3::Record], gap: i128, edge: i128) -> Outcome<()> {
    for sys in &s.layout.systems {
        let records = || {
            trace
                .iter()
                .filter(|row| row.system == sys.id && row.page == sys.page)
        };
        let path = |r: &z3::Record| {
            s.pages
                .get(r.page)
                .and_then(|p| p.paths.get(r.index))
                .ok_or(Stop::Missing("brace path"))
        };
        let find = |origin| {
            let mut rows = records().filter(|r| r.origin == origin);
            let one = path(rows.next().ok_or(Stop::Missing("brace or connector"))?)?;
            if rows.next().is_some() {
                return Err(Stop::Invalid("duplicate connector".into()));
            }
            Ok(one)
        };
        let join = find(z3::Origin::Connector)?;
        let Some(Command::Move(point)) = join.commands.first() else {
            return Err(Stop::Missing("connector axis"));
        };
        let mut right = None;
        for r in records().filter(|r| {
            matches!(
                r.origin,
                z3::Origin::Supplement {
                    kind: z3::ExtraKind::Instrument,
                    ..
                }
            )
        }) {
            let x = z3::carrier_bounds(path(r)?, z4::carrier_units)?.right;
            right = Some(right.map_or(x, |n: i128| n.max(x)));
        }
        z3::verify_carrier_brace(
            find(z3::Origin::Brace)?,
            z4::carrier_units,
            right.unwrap_or(edge),
            if right.is_some() { gap } else { 0 },
            z4::carrier_units(point.x)?,
            z4::carrier_units(join.stroke_sp.ok_or(Stop::Missing("connector width"))?)?,
            gap,
        )?;
    }
    Ok(())
}

pub(crate) fn original_style()->Style {
    Style {
        paper_mm: [210.05775, 296.926],
        sp_mm: 1.75,
        margins_sp: [8.57143; 4],
        gap_sp: 0.5,
        staff_gap_sp: 10.,
        system_gap_sp: 9.,
    }
}
pub fn prepare(input: &Input, p: &Plan) -> Outcome<Prepared> {
    prepare_with_groups(input,p,&BTreeMap::new())
}
pub fn prepare_with_groups(input:&Input,p:&Plan,groups:&BTreeMap<Id,Vec<Id>>)->Outcome<Prepared>{
    prepare_bound(input,p,groups,None,None)
}
fn prepare_bound(input:&Input,p:&Plan,groups:&BTreeMap<Id,Vec<Id>>,
    binding:Option<&z1::projection::course::Reading<'_>>, reference:Option<&Layout>)->Outcome<Prepared>{
    calculate_frame(input,p,groups,binding,reference,|ticket,s,scene,audit,labels|{
        ticket.validate_native(p, s, &scene, &labels, &[])?;
        let snapshot = z6::snapshot(p, &scene, s);
        Ok(Prepared { scene:scene.into(), style:*s, audit, snapshot })
    })
}
// The early reader borrows the exact plan which owns the checked cursor
// edges. No Scene, or other authority can escape this function.
pub(crate) fn inspect_frame(
    proof:&z1::projection::course::Reading<'_>,
    groups:&BTreeMap<Id,Vec<Id>>,
)->Outcome<(usize,usize,usize)> {
    let p=proof.plan;
    let input=Input{master_xml:p.master_xml.clone(),print_xml:p.print_xml.clone(),source:p.source.clone(),bindings:p.bindings.clone(),warnings:p.warnings.clone()};
    calculate_frame(&input,p,groups,Some(proof),None,|ticket,s,scene,audit,_|{
        ticket.check(p,s,&scene)?;
        Ok((scene.pages.len(),scene.layout.systems.len(),audit.unverified.len()))
    })
}
// Only the sequence of bar boundaries is borrowed. All ink, distances,
// anchors, exclusions, page capacities and collision checks are recomputed.
fn comparison_needs(reference: &Layout, actual: &Layout) -> Outcome<Vec<Need>> {
    let a = &reference.systems;
    let b = &actual.systems;
    if a.is_empty() || a.iter().any(|r| r.bars.is_empty())
        || !a.iter().flat_map(|r| &r.bars).eq(b.iter().flat_map(|r| &r.bars))
    {
        return Err(Stop::Invalid("comparison bar sequence".into()));
    }
    let mut needs=Vec::new();
    for (i,row) in a.iter().enumerate() {
        let start=row.bars[0];
        if i>0 {
            needs.push(if row.page!=a[i-1].page {Need::PageBefore(start)} else {Need::BreakBefore(start)});
        }
        for pair in row.bars.windows(2) { needs.push(Need::NoBreakAfter(pair[0])); }
    }
    Ok(needs)
}

fn calculate_frame<T>(
    input:&Input,
    p:&Plan,
    groups:&BTreeMap<Id,Vec<Id>>,
    bound:Option<&z1::projection::course::Reading<'_>>,
    reference:Option<&Layout>,
    finish:impl FnOnce(&transport::Transport<'_>, &Style,Scene,Audit,Vec<z4::LabelBinding>)->Outcome<T>
)->Outcome<T>{
    let original = original_style();
    let profile = transport::PRODUCT;
    let [fill, center, width, factor] = profile.errors;
    let reserve = budget::Limits {
        scale: [10500, 127],
        extent_sp: 170,
        fill,
        center,
        width,
        factor,
    }
    .edge()
    .ok_or(Stop::Missing("carrier reserve"))?;
    if reserve != profile.edge {
        return Err(Stop::Invalid("profile loss".into()));
    }
    let s = transport::planned(&original, Some(profile))?;
    let ticket = transport::Transport::bind(p, &original, &s, Some(profile))?;
    let media = z5::Media::new(profile.media_pt, profile.crop_pt, [0, 0])?;
    let sheet =
        z5::Sheet::for_output(input, p, &original, &s, reserve, media)?.bind_order(&ticket)?;
    let metrics = z2::measure_inner(p,&s,groups,bound)?.0;
    let changes = z1::changes(p)?
        .into_iter()
        .map(|x| (x.bar, x.previous, x.current))
        .collect::<Vec<_>>();
    let numbers = z1::bar_numbers(p)?
        .into_iter()
        .filter(|x| !x.implicit && x.number.is_some())
        .map(|x| (x.bar, x.number))
        .collect();
    let em = [22., 10., 11., 8.].map(|size| size * 25.4 / (72. * s.sp_mm));
    let b = z2::FixedBrace::new(&s)?;
    let boundary = z4::carrier_minimum_twice(original.margins_sp[0])? + 2 * i128::from(reserve);
    let gap = z4::carrier_minimum_twice(original.gap_sp)? + 4 * i128::from(reserve);
    let mut replayed = false;
    let (scene, (records, copies, names)) = framed::run(
        (&sheet, &ticket),
        p,
        &metrics,
        &s,
        64,
        framed::Receipts {
            changes: &changes,
            numbers,
            em,
            measure: label_metric,
        },
        |c| {
            if let Some(target) = reference {
                if !replayed {
                    replayed = true;
                    let needs = comparison_needs(target,c.layout)?;
                    if !needs.is_empty() {
                        return Ok(framed::Review::Revise(needs));
                    }
                }
                if !target.systems.iter().map(|r| (r.page,&r.bars))
                    .eq(c.layout.systems.iter().map(|r| (r.page,&r.bars))) {
                    return Err(Stop::Unresolved("comparison breaks infeasible".into()));
                }
            }
            if b.width() != c.brace_width {
                return Err(Stop::Invalid("brace width".into()));
            }
            let variants = c.keys.into_iter().map(|(key, (_, v))| (key, v)).collect();
            let parts = c
                .links
                .iter()
                .map(|x| z3::Segment {
                    link: x.link,
                    system: x.system,
                    left: x.left,
                    right: x.right,
                    incoming: x.incoming,
                    outgoing: x.outgoing,
                })
                .collect::<Vec<_>>();
            let arc = z3::ArcTop {
                units: z4::carrier_units,
                minimum: |v| Ok(2 * z4::carrier_units(v)?),
                minimum_twice: boundary,
            };
            let (core, guard) = match z6::inspect_bound(
                p,
                c.metrics,
                c.layout,
                &s,
                c.copies,
                &parts,
                (&c.ends, &variants, Some(arc)),
            )? {
                z6::Bound::Revise(v) => return Ok(framed::Review::Revise(v)),
                z6::Bound::Complete(v, g) => (v, g),
            };
            let base = z3::with_braces(
                &core,
                &s,
                |r, t, h, ids| brace::draw(b, &s, c.layout, r, t, h, ids),
                |_| Ok(b.width()),
            )?;
            let mut records = z3::trace_variants(p, c.metrics, &base, c.copies, &variants)?;
            let mut names = BTreeMap::new();
            let mut items = Vec::new();
            for x in c.extras {
                if let Some(text) = x.text
                    && names.insert(x.event, text).is_some()
                {
                    return Err(Stop::Invalid("duplicate label".into()));
                }
                items.push(z3::Addition {
                    system: x.system,
                    event: x.event,
                    point: x.point,
                    metric: x.metric,
                    kind: match x.kind {
                        z5::ExtraKind::Title => z3::ExtraKind::Title,
                        z5::ExtraKind::Instrument => z3::ExtraKind::Instrument,
                        z5::ExtraKind::PageNumber => z3::ExtraKind::PageNumber,
                        z5::ExtraKind::BarNumber => z3::ExtraKind::BarNumber,
                        z5::ExtraKind::Courtesy => z3::ExtraKind::Courtesy,
                    },
                });
            }
            let (scene, more) = z3::supplement(p, &base, &s, &items)?;
            records.extend(more);
            guard.check(&scene, &s, &records)?;
            brace_clearance(&scene, &records, gap, boundary)?;
            // This comparison does not certify external PDF path positions.
            Ok(framed::Review::Audited(
                scene,
                vec![],
                (records, c.copies.to_vec(), names),
            ))
        },
    )?;
    let labels = labels(names, &records)?;
    let evidence = Evidence {
        launches: None,
        pdf: None,
        warnings: input.warnings.clone(),
        plan_with_pdf: None,
        plan_without_pdf: None,
    };
    let audit = z6::verify_reading(
        input,
        p,
        &scene,
        &s,
        &evidence,
        &z6::Receipts {
            copies: &copies,
            records: &records,
            labels: &labels,
            em,
        },(groups,bound),
    )?;
    if !audit.failures.is_empty() {
        return Err(Stop::Unresolved(audit.failures.join(", ")));
    }
    finish(&ticket,&s,scene,audit,labels)
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn input() -> Input {
        let mut i = crate::beispiel::input();
        let defaults = r#"<defaults><scaling><millimeters>7</millimeters><tenths>40</tenths></scaling>
    <page-layout><page-height>1696.72</page-height><page-width>1200.33</page-width><page-margins type="both"><left-margin>85.7143</left-margin><right-margin>85.7143</right-margin><top-margin>85.7143</top-margin><bottom-margin>85.7143</bottom-margin></page-margins></page-layout></defaults><part-list>"#;
        for xml in [&mut i.master_xml, &mut i.print_xml] {
            *xml = xml.replace("<part-list>", defaults);
        }
        i
    }
    #[test]
    fn native_scene_preserves_all_sources_and_warning_multiplicity() -> Outcome<()> {
        let mut i = input();
        i.warnings = vec!["check".into(), "check".into()];
        let p = z1::plan(&i)?;
        let a = prepare(&i, &p)?;
        let b = prepare(&i, &p)?;
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.scene(), b.scene());
        assert_eq!(a.style(), b.style());
        assert_eq!(a.audit(), b.audit());
        assert!(!a.scene().pages.is_empty());
        assert!(a.audit().failures.is_empty());
        assert!(!a.audit().unverified.is_empty());
        i.warnings.pop();
        assert!(prepare(&i, &p).is_err());
        Ok(())
    }
    #[test]
    fn shared_scene_cannot_mutate_the_approved_paths() -> Outcome<()> {
        let i=input();
        let p=z1::plan(&i)?;
        let prepared=prepare(&i,&p)?;
        let mut detached=prepared.shared_scene();
        assert!(std::sync::Arc::ptr_eq(&detached,&prepared.shared_scene()));
        std::sync::Arc::make_mut(&mut detached).pages.clear();
        assert_ne!(&*detached,prepared.scene());
        assert_eq!(prepared.snapshot(), z6::snapshot(&p,prepared.scene(),prepared.style()));
        Ok(())
    }
    #[test]
    fn stale_input_or_changed_geometry_fails_before_output() -> Outcome<()> {
        let i = input();
        let p = z1::plan(&i)?;
        for mutation in 0..4 {
            let mut j = i.clone();
            match mutation {
                0 => j.master_xml = j.master_xml.replace("1696.72", "1696.71"),
                1 => j.source[0].end = j.source[0].onset,
                2 => j.bindings[0].print_notes.clear(),
                _ => j.print_xml = j.print_xml.replace("85.7143", "85.7142"),
            }
            assert!(prepare(&j, &p).is_err());
        }
        Ok(())
    }
}

#[cfg(test)]
mod comparison_break_tests {
    use super::*;

    fn layout(rows: &[(usize, &[Id])]) -> Layout {
        Layout {
            systems: rows
                .iter()
                .enumerate()
                .map(|(id, &(page, bars))| System {
                    id,
                    page,
                    bars: bars.to_vec(),
                    bounds: Bounds {
                        left: 0.,
                        top: 0.,
                        right: 24.,
                        bottom: 12.,
                    },
                    staff_mid_y: vec![3., 9.],
                })
                .collect(),
            anchors: vec![],
        }
    }

    #[test]
    fn replay_uses_ordered_bar_ids_and_preserves_page_boundaries() {
        let old = layout(&[(0, &[12, 4]), (0, &[20]), (1, &[8, 31])]);
        let free = layout(&[(0, &[12]), (1, &[4, 20, 8, 31])]);
        let expected = vec![
            Need::NoBreakAfter(12),
            Need::BreakBefore(20),
            Need::PageBefore(8),
            Need::NoBreakAfter(8),
        ];
        for independent in [old.clone(), old] {
            assert_eq!(comparison_needs(&independent, &free).unwrap(), expected);
        }
    }

    #[test]
    fn comparison_never_synthesizes_missing_or_reordered_bars() {
        let free = layout(&[(0, &[11, 6, 9])]);
        for bad in [
            layout(&[]),
            layout(&[(0, &[]), (1, &[11, 6, 9])]),
            layout(&[(0, &[11, 9, 6])]),
            layout(&[(0, &[11, 6])]),
            layout(&[(0, &[11, 6, 6, 9])]),
        ] {
            assert!(comparison_needs(&bad, &free).is_err());
        }
    }

    #[test]
    fn single_system_does_not_invent_a_page_break() {
        let score = layout(&[(0, &[45])]);
        assert!(comparison_needs(&score, &score).unwrap().is_empty());
    }
}

#[cfg(test)]
#[path = "satz_druck_tests.rs"]
mod multi_voice_tests;
