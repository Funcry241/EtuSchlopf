use super::*;

type Labels = (Option<String>, Option<String>);
pub(super) fn document_labels(xml: &str) -> Outcome<Labels> {
    let d = Document::parse(xml).map_err(|e| bad(e.to_string()))?;
    let root = d.root_element();
    let literal = |n: Node<'_, '_>| -> Outcome<String> {
        leaf(n)?;
        Ok(n.text().ok_or_else(|| bad("empty label"))?.to_owned())
    };
    let title = one(root, "movement-title")?.map(literal).transpose()?;
    let instrument = if let Some(list) = one(root, "part-list")? {
        let item = one(list, "score-part")?.ok_or_else(|| bad("score-part"))?;
        let part = one(root, "part")?.ok_or_else(|| bad("part"))?;
        require(
            item.attribute("id").is_some() && item.attribute("id") == part.attribute("id"),
            "part identity",
        )?;
        one(item, "part-name")?.map(literal).transpose()?
    } else {
        None
    };
    Ok((title, instrument))
}
pub fn labels(p: &Plan) -> Outcome<Labels> {
    let title = document_labels(&p.master_xml)?;
    require(
        title == document_labels(&p.print_xml)?,
        "title or part name differs",
    )?;
    Ok(title)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarNumber {
    pub bar: Id,
    pub number: Option<String>,
    pub implicit: bool,
    pub pickup: Option<bool>,
}
type LabelRow = (Option<String>, bool, Option<Time>);
pub(super) fn bar_data(xml: &str) -> Outcome<Vec<LabelRow>> {
    let d = Document::parse(xml).map_err(|e| bad(e.to_string()))?;
    d.descendants()
        .filter(|n| n.has_tag_name("measure"))
        .map(|m| {
            let implicit = match m.attribute("implicit") {
                Some("yes") => true,
                Some("no") | None => false,
                _ => return Err(bad("ambiguous implicit measure")),
            };
            let number = m
                .attribute("number")
                .filter(|x| !x.trim().is_empty())
                .map(str::to_owned);
            let meter = if let Some(t) = m.descendants().find(|x| x.has_tag_name("time")) {
                Some(Time::new(
                    positive(val(t, "beats")?)?
                        .checked_mul(4)
                        .ok_or_else(overflow)?,
                    positive(val(t, "beat-type")?)? as u64,
                )?)
            } else {
                None
            };
            Ok((number, implicit, meter))
        })
        .collect()
}
pub fn bar_numbers(p: &Plan) -> Outcome<Vec<BarNumber>> {
    let data = bar_data(&p.print_xml)?;
    require(
        data == bar_data(&p.master_xml)? && data.len() == p.measures.len(),
        "bar numbers or meter differ",
    )?;
    let mut rows = p
        .measures
        .iter()
        .zip(data)
        .enumerate()
        .map(|(i, (bar, (number, implicit, meter)))| {
            let pickup = if i != 0 {
                Some(false)
            } else {
                require(bar.start == Time::new(0, 1)?, "first measure offset")?;
                meter.and_then(|m| {
                    let a = i128::from(bar.end.num) * i128::from(m.den);
                    let b = i128::from(m.num) * i128::from(bar.end.den);
                    if a < b && implicit {
                        Some(true)
                    } else if a == b && !implicit {
                        Some(false)
                    } else {
                        None
                    }
                })
            };
            Ok(BarNumber {
                bar: bar.id,
                number,
                implicit,
                pickup,
            })
        })
        .collect::<Outcome<Vec<_>>>()?;
    count_full_bars(&mut rows);
    Ok(rows)
}
/// An upbeat is not counted. A source which numbers it as bar one prints
/// every later bar one lower; a source which starts at zero is right already.
/// Any other numbering is the choice of the source and stays as it is.
fn count_full_bars(rows: &mut [BarNumber]) {
    let ordinal = |(i, r): (usize, &BarNumber)| r.number.as_deref() == Some(&*(i + 1).to_string());
    if rows.first().is_none_or(|r| r.pickup != Some(true)) || !rows.iter().enumerate().all(ordinal) {
        return;
    }
    for (i, r) in rows.iter_mut().enumerate() {
        r.number = Some(i.to_string());
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub bar: Id,
    pub staff: u8,
    pub previous: Id,
    pub current: Id,
}
/// Potential cautionary display before 'bar', not a second musical change.
/// Candidates depend on the actual break selected by Z5.
pub fn changes(plan: &Plan) -> Outcome<Vec<Change>> {
    let mut result = vec![];
    let mut state = Map::new();
    for bar in &plan.measures {
        let mut rows = plan
            .events
            .iter()
            .filter(|e| e.bar == bar.id)
            .filter_map(|e| {
                let k = match e.kind {
                    EventKind::Clef(_) => 0,
                    EventKind::Key(_) => 1,
                    EventKind::Meter(_) => 2,
                    _ => return None,
                };
                Some((e, k))
            })
            .collect::<Vec<_>>();
        rows.sort_by(|(a, ka), (b, kb)| {
            (i128::from(a.at.num) * i128::from(b.at.den))
                .cmp(&(i128::from(b.at.num) * i128::from(a.at.den)))
                .then(a.staff.cmp(&b.staff))
                .then(ka.cmp(kb))
        });
        for (e, k) in rows {
            require(e.visible, "unresolved hidden attribute")?;
            if let Some(old) = state.insert((e.staff, k), e) {
                require(old.at != e.at, "duplicate or pre-announced attribute")?;
                if e.at == bar.start && old.kind != e.kind {
                    result.push(Change {
                        bar: bar.id,
                        staff: e.staff,
                        previous: old.id,
                        current: e.id,
                    });
                }
            }
        }
    }
    Ok(result)
}

/// Numbers remain the metric authority, including for an explicitly drawn C.
pub(super) fn meter_display(n: Node<'_, '_>, a: i64, b: i64) -> Outcome<String> {
    require(
        n.attributes().all(|attr| {
            attr.namespace().is_none()
                && (attr.name() == "symbol"
                    || (attr.name() == "print-object" && attr.value() == "yes"))
        }),
        "unsupported meter scope or format",
    )?;
    match n.attribute("symbol") {
        Some("common") if (a, b) == (4, 4) => Ok("common".into()),
        None | Some("normal") => Ok(format!("{a}/{b}")),
        _ => Err(bad("unsupported or contradictory time symbol")),
    }
}

#[derive(Debug, PartialEq, Eq)]
struct MeterRow {
    bar: Id,
    staff: u8,
    beats: i64,
    unit: i64,
    symbol: Option<String>,
    display: String,
}
fn meter_rows(xml: &str) -> Outcome<Vec<MeterRow>> {
    let doc = Document::parse(xml).map_err(|e| bad(e.to_string()))?;
    let part = one(doc.root_element(), "part")?.ok_or_else(|| bad("meter part"))?;
    let mut result = vec![];
    let mut count = 1_u8;
    let mut declared = false;
    for (i, bar) in part
        .children()
        .filter(|n| n.has_tag_name("measure"))
        .enumerate()
    {
        let mut met = false;
        for at in bar.children().filter(|n| n.has_tag_name("attributes")) {
            if let Some(st) = one(at, "staves")? {
                require(i == 0 && !met && !declared, "ambiguous meter staves")?;
                count = num(leaf(st)?)?;
                require(matches!(count, 1 | 2), "invalid meter staves")?;
                declared = true;
            }
            if let Some(n) = one(at, "time")? {
                require(!met, "duplicate meter")?;
                met = true;
                fields(n, "beats beat-type")?;
                let beats = positive(val(n, "beats")?)?;
                let unit = positive(val(n, "beat-type")?)?;
                let display = meter_display(n, beats, unit)?;
                for staff in 1..=count {
                    result.push(MeterRow {
                        bar: i as Id + 1,
                        staff,
                        beats,
                        unit,
                        symbol: n.attribute("symbol").map(str::to_owned),
                        display: display.clone(),
                    });
                }
            }
        }
    }
    Ok(result)
}
/// Read-only check. The caller must supply the actual pre-projection bytes.
pub fn meter_proof(original: &str, plan: &Plan) -> Outcome<()> {
    let a = meter_rows(original)?;
    let b = meter_rows(&plan.master_xml)?;
    let c = meter_rows(&plan.print_xml)?;
    let mut ids = Set::new();
    require(
        plan.events
            .iter()
            .enumerate()
            .all(|(i, e)| e.id == i as Id + 1 && ids.insert(e.id)),
        "event index mismatch",
    )?;
    let mut events = plan
        .events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Meter(_)));
    require(a.len() == b.len() && a.len() == c.len(), "meter coverage")?;
    for ((row, m), p) in a.into_iter().zip(b).zip(c) {
        let e = events.next().ok_or_else(|| bad("missing meter event"))?;
        let bar = plan
            .measures
            .get((row.bar - 1) as usize)
            .ok_or_else(|| bad("missing meter bar"))?;
        require(
            row == m
                && row == p
                && e.staff == row.staff
                && e.bar == row.bar
                && bar.id == row.bar
                && e.visible
                && e.at == bar.start
                && e.end == e.at
                && e.kind == EventKind::Meter(row.display.clone()),
            "meter origin, scope or drawing changed",
        )?;
    }
    require(events.next().is_none(), "extra meter event")
}
