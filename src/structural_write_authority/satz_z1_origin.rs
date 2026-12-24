//! Separate receipt for every input. An ordinal is a coordinate, never an identity.
//! Only the authenticated owner may supply the ranges and source/attack/fragment IDs.
use super::*;
use std::ops::Range;
#[derive(Clone, Debug)]
pub struct HeadReceipt {
    pub source: Id,
    pub attack: Id,
    pub fragment: Id,
    pub part: usize,
    pub bytes: Range<usize>,
}
#[derive(Clone, Debug)]
pub struct Snapshot<'a> {
    pub xml: &'a str,
    pub heads: Vec<HeadReceipt>,
}
type Index = Map<Id, Vec<usize>>;
type Lineage = Map<Id, (Id, Vec<Id>)>;
impl Snapshot<'_> {
    pub(super) fn index(&self) -> Outcome<(Index, Lineage)> {
        let doc = Document::parse(self.xml).map_err(|e| bad(e.to_string()))?;
        let mut ranges = Map::new();
        let mut emissions = Set::new();
        for row in &self.heads {
            require(
                ranges
                    .insert((row.bytes.start, row.bytes.end), row)
                    .is_none()
                    && emissions.insert((row.fragment, row.part)),
                "duplicate receipt",
            )?;
        }
        let mut index = Index::new();
        let mut ancestry = Lineage::new();
        let mut fragments = Map::new();
        for (i, n) in doc
            .descendants()
            .filter(|x| x.has_tag_name("note"))
            .enumerate()
        {
            if one(n, "rest")?.is_some() {
                continue;
            }
            let row = ranges
                .remove(&(n.range().start, n.range().end))
                .ok_or_else(|| bad(format!("missing range at {i}")))?;
            require(
                fragments
                    .insert(row.fragment, row.source)
                    .is_none_or(|v| v == row.source),
                "fragment reassigned",
            )?;
            index.entry(row.source).or_default().push(i);
            let (attack, chain) = ancestry.entry(row.source).or_insert((row.attack, vec![]));
            require(*attack == row.attack, "attack reassigned")?;
            if chain.last() != Some(&row.fragment) {
                chain.push(row.fragment)
            }
        }
        require(ranges.is_empty(), "stale ranges")?;
        Ok((index, ancestry))
    }
}
/// Source time here is committed written time. Never overwrite the separate
/// performance domain to obtain this equality. Caller retains both ledgers.
pub fn plan_with_origin(
    source: &[Source],
    warnings: &[String],
    origin: Snapshot<'_>,
    master: Snapshot<'_>,
    print: Snapshot<'_>,
) -> Outcome<Plan> {
    plan_with_origin_groups(source, warnings, origin, master, print, &[])
}
pub fn plan_with_origin_groups(
    source: &[Source],
    warnings: &[String],
    origin: Snapshot<'_>,
    master: Snapshot<'_>,
    print: Snapshot<'_>,
    groups: &[BeamGroup],
) -> Outcome<Plan> {
    check_origins(source, warnings, &origin, &master, &print, groups, [&[], &[]])
}

/// Run the entire origin check after both writers have authenticated the
/// non-pitched cursor moves. Coordinates alone confer no authority. The
/// internal plan cannot escape this audit, even on a complete match.
pub fn audit_origin_advances(
    source: &[Source],
    warnings: &[String],
    origin: &Snapshot<'_>,
    master: &Snapshot<'_>,
    print: &Snapshot<'_>,
    pair: &[Vec<WrittenAdvance>; 2],
) -> Outcome<()> {
    require(!pair[0].is_empty() && pair[0].len() == pair[1].len(),
        "empty or different advance populations")?;
    check_origins(source, warnings, origin, master, print, &[], [&pair[0], &pair[1]]).map(drop)
}

fn check_origins(
    source: &[Source],
    warnings: &[String],
    origin: &Snapshot<'_>,
    master: &Snapshot<'_>,
    print: &Snapshot<'_>,
    groups: &[BeamGroup],
    advances: [&[WrittenAdvance]; 2],
) -> Outcome<Plan> {
    require(
        custody::document_labels(origin.xml)? == custody::document_labels(master.xml)?,
        "original labels changed",
    )?;
    require(
        custody::bar_data(origin.xml)? == custody::bar_data(master.xml)?,
        "original measure identity changed",
    )?;
    let (a, orig) = origin.index()?;
    let (b, m) = master.index()?;
    let (c, p) = print.index()?;
    require(orig == m && m == p, "origin/attack/fragment changed")?;
    let make = |left: &Snapshot<'_>, right: &Snapshot<'_>, x: &Index, y: &Index| Input {
        source: source.to_vec(),
        warnings: warnings.to_vec(),
        master_xml: left.xml.into(),
        print_xml: right.xml.into(),
        bindings: x
            .iter()
            .map(|(&source, v)| Binding {
                source,
                master_notes: v.clone(),
                print_notes: y[&source].clone(),
            })
            .collect(),
    };
    let input = make(master, print, &b, &c);
    let phase = |stage: &'static str| move |why: Stop| match why {
        Stop::Unresolved(detail) => bad(format!("{stage}: {detail}")),
        other => other,
    };
    let before = read_bound(origin.xml, &make(origin, master, &a, &b), false, groups)
        .map_err(phase("origin"))?;
    // A serialized lane switch may interrupt the voice-keyed reader.
    // Retry only the explicit chain of the bound original, never a guessed
    // neighbour. Each original fragment must occupy its own target ordinal.
    let read_target=|doc:&Snapshot<'_>, index:&Index, print:bool, steps:&[WrittenAdvance]| {
        match read_bound_with_advances(doc.xml,&input,print,groups,steps) {
            Err(Stop::Unresolved(why)) if groups.is_empty() && why.contains("missing beam start")=>{
                let edges=projection::from_original(&before,index)?;
                require(!edges.is_empty(),"no original beam chain")?;
                bind_source(read::read_advances(doc.xml,edges,steps)?,&input,print)
            }
            result=>result,
        }
    };
    let committed=read_target(master,&b,false,advances[0]).map_err(phase("master"))?;
    before.check(&committed).map_err(phase("origin/master"))?;
    let written=read_target(print,&c,true,advances[1]).map_err(phase("master/print"))?;
    let plan=finish_bound_scores(&input,committed,written).map_err(phase("master/print"))?;
    meter_proof(origin.xml, &plan)?;
    Ok(plan)
}

/// The caller hands this to the existing rest owner. No XML is written here.
/// Identical-looking forwards never mint a rest. Both ranges must come from
/// the same separately verified non-pitched continuation.
#[derive(Clone, Debug)]
pub struct RestCarrier {
    pub original: Range<usize>,
    pub current: Range<usize>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestProposal {
    pub replace: Range<usize>,
    pub original: Range<usize>,
    pub at: Time,
    pub end: Time,
    pub staff: u8,
    pub voice: String,
    pub visible: bool,
}
pub fn proven_rests(
    origin: &str,
    candidate: &str,
    carriers: &[RestCarrier],
) -> Outcome<Vec<RestProposal>> {
    let original = Document::parse(origin).map_err(|e| bad(e.to_string()))?;
    let document = Document::parse(candidate).map_err(|e| bad(e.to_string()))?;
    let mut by_forward = Map::new();
    let mut used = Set::new();
    for c in carriers {
        require(
            used.insert((c.original.start, c.original.end))
                && by_forward
                    .insert((c.current.start, c.current.end), c)
                    .is_none(),
            "duplicate rest receipt",
        )?;
    }
    let mut edits = vec![];

    for (ord, n) in document
        .descendants()
        .filter(|x| x.has_tag_name("forward") || x.has_tag_name("note"))
        .enumerate()
    {
        if n.has_tag_name("forward") {
            let c = by_forward
                .remove(&(n.range().start, n.range().end))
                .ok_or_else(|| bad("unproven cursor"))?;
            let r = original
                .descendants()
                .find(|x| x.has_tag_name("note") && x.range() == c.original)
                .ok_or_else(|| bad("unbound original"))?;
            require(
                one(r, "rest")?.is_some() && n.attributes().len() == 0,
                "no original rest",
            )?;
            fields(n, "duration voice staff")?;
            for k in ["duration", "voice", "staff"] {
                require(val(n, k)? == val(r, k)?, "rest carrier changed")?
            }
            edits.push((ord, c));
        }
    }
    require(by_forward.is_empty(), "unused rest receipt")?;
    // Private comparison copy only. A proposal is not an output or permission.
    let mut trial = candidate.to_owned();
    for (_, e) in edits.iter().rev() {
        trial.replace_range(e.current.clone(), &origin[e.original.clone()])
    }
    let source = read::read(origin, Map::new())?;
    let after = read::read(&trial, Map::new())?;
    let source_notes = original
        .descendants()
        .filter(|x| x.has_tag_name("note"))
        .collect::<Vec<_>>();
    edits
        .into_iter()
        .map(|(i, c)| {
            let j = source_notes
                .iter()
                .position(|x| x.range() == c.original)
                .ok_or_else(|| bad("lost origin"))?;
            let a = source.events.get(j).ok_or_else(|| bad("rest origin"))?;
            let b = after.events.get(i).ok_or_else(|| bad("rest candidate"))?;
            require(
                a.kind == EventKind::Rest
                    && b.kind == EventKind::Rest
                    && (a.staff, &a.voice, a.at, a.end, a.bar, a.visible)
                        == (b.staff, &b.voice, b.at, b.end, b.bar, b.visible),
                "rest position changed",
            )?;
            Ok(RestProposal {
                replace: c.current.clone(),
                original: c.original.clone(),
                at: a.at,
                end: a.end,
                staff: a.staff,
                voice: a.voice.clone(),
                visible: a.visible,
            })
        })
        .collect()
}
/// Only after an authenticated, topology-preserving stem receipt.
/// The caller must additionally bind the exact group and both scene proofs.
pub fn check_stem_order(pair: &[Snapshot<'_>; 2]) -> Outcome<()> {
    let [a, b] = pair;
    require(
        a.xml != b.xml && !a.heads.is_empty(),
        "absent stem transition",
    )?;
    let old = a.index()?;
    let new = b.index()?;
    require(old == new, "stem source order changed")?;
    for s in pair {
        require(
            s.heads
                .windows(2)
                .all(|p| p[0].bytes.end <= p[1].bytes.start),
            "unordered stem receipts",
        )?;
    }
    let identity = |h: &HeadReceipt| (h.source, h.attack, h.fragment, h.part);
    require(
        a.heads
            .iter()
            .map(identity)
            .eq(b.heads.iter().map(identity)),
        "stem emission changed",
    )
}

/// A comparison coordinate. It cannot authorize a Plan or a change to the XML.
#[derive(Clone, Debug)]
pub struct WrittenAdvance {
    pub bytes: Range<usize>,
    pub bar: Id,
    pub at: i64,
    pub end: i64,
    pub unit: i64,
    pub staff: u8,
    pub voice: String,
}

/// Run both independent comparisons even if the first one fails. Only the
/// actual owner can establish displacement. Never return a release token here.
pub fn compare_rest_advances(
    source:&[Source], original:&Snapshot<'_>, master:&Snapshot<'_>, print:&Snapshot<'_>,
    advances:&[Vec<WrittenAdvance>;2]
) -> Outcome<[Outcome<()>;2]> {
    let (a,orig)=original.index()?;
    let (b,m)=master.index()?;
    let (c,p)=print.index()?;
    require(orig==m && m==p,"origin/attack/fragment changed")?;
    let pair=|left:&Index,right:&Index| Input{
        source:source.to_vec(), master_xml:String::new(),print_xml:String::new(),warnings:Vec::new(),
        bindings:left.iter().map(|(&id,notes)| Binding{source:id,master_notes:notes.clone(),
            print_notes:right[&id].clone()}).collect(),
    };
    let input=pair(&b,&c);
    let before=read_bound(original.xml,&pair(&a,&b),false,&[]);
    let middle=read_bound_with_advances(master.xml,&input,false,&[],&advances[0]);
    let last=read_bound_with_advances(print.xml,&input,true,&[],&advances[1]);
    let middle=middle?;
    Ok([before.and_then(|score|score.check(&middle)),last.and_then(|score|middle.check(&score))])
}
/// A report, never a Plan. Independently collect every changed head even
/// when a cursor, octave or voice prevents the full comparison.
#[derive(Debug)]
pub struct BoundPairReport {
    pub changes: Vec<(Id, Id, usize, Vec<String>)>,
    pub comparison: Outcome<()>,
    pub geometry: Option<Outcome<(usize, usize)>>,
}

type Part = (Id, Id, usize);

fn parts<'a>(s: &Snapshot<'a>) -> Map<Part, &'a str> {
    // Caller has already authenticated every byte range and its uniqueness.
    s.heads
        .iter()
        .map(|h| ((h.source, h.fragment, h.part), &s.xml[h.bytes.clone()]))
        .collect()
}

fn head_children(xml: &str) -> Outcome<Map<String, Vec<&str>>> {
    let doc = Document::parse(xml).map_err(|why| bad(why.to_string()))?;
    let mut result = Map::<String, Vec<&str>>::new();
    for child in doc.root_element().children().filter(Node::is_element) {
        result
            .entry(child.tag_name().name().into())
            .or_default()
            .push(&xml[child.range()]);
    }
    Ok(result)
}

fn changed_fields(a: Option<&str>, b: Option<&str>) -> Vec<String> {
    let (Some(a), Some(b)) = (a, b) else {
        return vec![
            if a.is_some() {
                "left-only"
            } else {
                "right-only"
            }
            .into(),
        ];
    };
    if let (Ok(x), Ok(y)) = (head_children(a), head_children(b)) {
        let changed: Vec<_> = x
            .keys()
            .chain(y.keys())
            .collect::<Set<_>>()
            .into_iter()
            .filter(|k| x.get(*k) != y.get(*k))
            .cloned()
            .collect();
        if !changed.is_empty() {
            return changed;
        }
    }
    vec!["xml".into()]
}

pub fn inspect_bound_pair(
    source: &[Source],
    warnings: &[String],
    left: &Snapshot<'_>,
    right: &Snapshot<'_>,
) -> Outcome<BoundPairReport> {
    let (a, orig) = left.index()?;
    let (b, next) = right.index()?;
    require(orig == next, "origin/attack/fragment changed")?;
    let x = parts(left);
    let y = parts(right);
    let changes = x
        .keys()
        .chain(y.keys())
        .collect::<Set<_>>()
        .into_iter()
        .filter(|k| x.get(*k) != y.get(*k))
        .map(|k| (k.0, k.1, k.2, changed_fields(x.get(k).copied(), y.get(k).copied())))
        .collect();
    let input = Input {
        source: source.to_vec(),
        warnings: warnings.to_vec(),
        master_xml: left.xml.into(),
        print_xml: right.xml.into(),
        bindings: a
            .iter()
            .map(|(&id, notes)| Binding {
                source: id,
                master_notes: notes.clone(),
                print_notes: b[&id].clone(),
            })
            .collect(),
    };
    let checked = (|| {
        require(
            custody::document_labels(left.xml)? == custody::document_labels(right.xml)?,
            "document labels changed",
        )?;
        require(
            custody::bar_data(left.xml)? == custody::bar_data(right.xml)?,
            "measure identity changed",
        )?;
        plan(&input)
    })();
    let geometry = checked.as_ref().ok().map(|p| {
        crate::satz_druck::prepare(&input, p)
            .map(|d| (d.scene().pages.len(), d.audit().unverified.len()))
    });
    Ok(BoundPairReport {
        changes,
        comparison: checked.map(|_| ()),
        geometry,
    })
}

#[cfg(test)]
mod pair_tests {
    use super::*;
    fn snapshot<'a>(input: &Input, xml: &'a str) -> Snapshot<'a> {
        let doc = Document::parse(xml).unwrap();
        let notes = doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .collect::<Vec<_>>();
        let mut heads = Vec::new();
        for b in &input.bindings {
            for (part, &i) in b.master_notes.iter().enumerate() {
                heads.push(HeadReceipt {
                    source: b.source,
                    attack: b.source,
                    fragment: b.source,
                    part,
                    bytes: notes[i].range(),
                });
            }
        }
        Snapshot { xml, heads }
    }
    #[test]
    fn cursor_audit_never_authorizes_a_plain_plan() {
        let i = crate::beispiel::shifted_input(18);
        let cursor = "<forward><duration>2</duration><voice>2</voice><staff>2</staff></forward>";
        let xml = i.master_xml.replacen("<note><rest/>",
            &format!("{cursor}<backup><duration>2</duration></backup><note><rest/>"), 1);
        let at = xml.find(cursor).unwrap();
        let a = snapshot(&i, &i.master_xml);
        let b = snapshot(&i, &xml);
        let c = WrittenAdvance {
            bytes: at..at + cursor.len(), bar: 1, at: 0, end: 2,
            unit: 2, staff: 2, voice: "2".to_string(),
        };
        let pair = [vec![c.clone()], vec![c.clone()]];
        let audit = |p: &[Vec<WrittenAdvance>; 2]| {
            audit_origin_advances(&i.source, &[], &a, &b, &b, p)
        };
        assert_eq!(audit(&pair), Ok(()));
        assert!(plan_with_origin(&i.source, &[], a.clone(), b.clone(), b.clone()).is_err());
        assert!(audit(&[vec![], vec![]]).is_err());
        assert!(audit(&[vec![c.clone()], vec![]]).is_err());
        for side in 0..2 {
            let mut p = pair.clone();
            p[side][0].bytes.end -= 1;
            assert!(audit(&p).is_err());
            let mut p = pair.clone();
            p[side][0].voice = "3".to_string();
            assert!(audit(&p).is_err());
            let mut p = pair.clone();
            p[side][0].end += 1;
            assert!(audit(&p).is_err());
        }
        let mut stale = b.clone();
        stale.heads[0].fragment += 1;
        assert!(audit_origin_advances(&i.source, &[], &a, &b, &stale, &pair).is_err());
        assert!(audit_origin_advances(&i.source, &[], &a, &a, &a, &pair).is_err());
    }
    #[test]
    fn pair_uses_receipts_even_when_xml_matches() {
        let i = crate::beispiel::shifted_input(13);
        let a = snapshot(&i, &i.master_xml);
        let mut b = a.clone();
        b.heads.reverse();
        let compare = |b: &Snapshot<'_>| inspect_bound_pair(&i.source, &[], &a, b);
        let clean = compare(&b).unwrap();
        assert_eq!(clean.comparison, Ok(()));
        assert!(clean.changes.is_empty() && clean.geometry.is_some());
        b.heads[0].attack += 99;
        assert!(compare(&b).is_err());
        let mut stale = a.clone();
        stale.heads[0].bytes.end -= 1;
        assert!(compare(&stale).is_err());
        let mut incomplete = a.clone();
        incomplete.heads.pop();
        assert!(compare(&incomplete).is_err());
    }
    #[test]
    fn pair_reports_later_differences_despite_first_error() {
        let i = crate::beispiel::input();
        let a = snapshot(&i, &i.master_xml);
        let edited = i.master_xml.replace("<voice>1</voice>", "<voice>3</voice>");
        let b = snapshot(&i, &edited);
        let r = inspect_bound_pair(&i.source, &[], &a, &b).unwrap();
        assert!(r.comparison.is_err() && r.geometry.is_none());
        assert!(r.changes.len() > 1 && r.changes.iter().all(|row| row.3 == ["voice"]));
        assert!(
            inspect_bound_pair(&i.source, &[], &a, &a)
                .unwrap()
                .comparison
                .is_ok()
        );
    }
}
