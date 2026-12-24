//! Shared-contract adapter. The caller supplies verified Z1 receipts and
//! the final Z3 inspector. No implicit inspector, loss bound or text face.
use crate::{vertrag::*, z1, z2, z5};
use std::collections::BTreeMap;
pub struct Receipts<'a> {
    pub changes: &'a [(Id, Id, Id)],
    pub numbers: BTreeMap<Id, Option<String>>,
    pub em: [f64; 4],
    pub measure: z5::LabelMeasure,
}
pub struct Candidate<'a> {
    pub layout: &'a Layout,
    pub metrics: &'a Metrics,
    pub copies: &'a [Anchor],
    pub links: &'a [z5::Segment],
    pub ends: Vec<(Id, usize, f64)>,
    pub keys: BTreeMap<(usize, Id), (Id, Metric)>,
    pub extras: Vec<z5::Addition>,
    pub brace_width: f64,
}
/// T contains e.g. all approved records including text ownership.
/// The inspector must check the full scene and supply ALL critical pairs.
/// Unknown or incomplete coverage must return Err, never an empty set.
pub enum Review<T> {
    Revise(Vec<Need>),
    Audited(Scene, Vec<z5::CriticalPair>, T),
}
pub fn run<T, O>(
    (sheet, order): (&z5::OrderSheet<'_, '_, O>, &O),
    p: &Plan,
    m: &Metrics,
    s: &Style,
    limit: usize,
    source: Receipts<'_>,
    mut review: impl FnMut(Candidate<'_>) -> Outcome<Review<T>>,
) -> Outcome<(Scene, T)> {
    let (title, instrument) = z1::labels(p)?;
    let brace_width = z2::brace_width(8. + s.staff_gap_sp)?;
    let b = z2::brace_local()?.1;
    if brace_width != (8. + s.staff_gap_sp) * (b.right - b.left) / (b.bottom - b.top) {
        return Err(Stop::Unresolved("inconsistent brace width".into()));
    }
    let f = z5::Framed::new(p, m, s, &z1::bar_styles(p)?, z2::LIGHT_HEAVY)?
        .with_order(sheet, order)?
        .with_keys(|p, k, c| Ok(z2::repeat_key(p, k, c)?.0))
        .with_reservations(z5::Reservations {
            brace_ink: Some(b),
            ..Default::default()
        })?
        .with_changes(source.changes, |bar, pairs| {
            z2::announcement(p, m, s, bar, pairs)
        })?
        .with_labels(
            z5::Labels {
                title,
                instrument,
                numbers: source.numbers,
                em: source.em,
            },
            source.measure,
        )?;
    let mut receipt = None;
    let scene = f.checked_optical(limit,true, |raw,layout, copies, links,metrics| {
        let c = Candidate {
            layout,metrics,
            copies,
            links,
            ends: f.bar_ends(raw)?,
            keys: f.key_bindings(raw)?,
            extras: f.additions(raw)?,
            brace_width,
        };
        match review(c)? {
            Review::Revise(needs) => Ok(Inspection::Revise(needs)),
            Review::Audited(scene, pairs, records) => {
                let needs = z5::output_needs(&pairs)?;
                if needs.is_empty() {
                    receipt = Some(records);
                    Ok(Inspection::Complete(scene))
                } else {
                    Ok(Inspection::Revise(needs))
                }
            }
        }
    })?;
    Ok((
        scene,
        receipt.ok_or_else(|| Stop::Invalid("missing records".into()))?,
    ))
}
