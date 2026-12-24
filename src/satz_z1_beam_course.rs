//! Independent proof, before layout, of the edge set at all three writers.
//! This reader consumes the current adoption receipts. It never amends a
//! document. Diagnostic counts never authorize publication. A separate live replay
//! authenticates the printed course for the normal admission checks.
use super::*;

#[derive(Default, Clone)]
pub(crate) struct Transit {
    steps: Vec<(usize, WrittenAdvance, Time, Time)>,
    used: Map<(u8, Id, Id), usize>,
    pub(in crate::z1) display: Option<Stop>,
}
impl Transit {
    pub(in crate::z1) fn observe(&mut self, n: usize, r: &WrittenAdvance, at: Time, end: Time) {
        self.steps.push((n, r.clone(), at, end));
    }
    pub(in crate::z1) fn bind(
        &mut self,
        events: &[Event],
        level: u8,
        left: Id,
        right: Id,
    ) -> Outcome<()> {
        let a = &events[left as usize - 1];
        let b = &events[right as usize - 1];
        let same = |e: &Event| (e.bar, e.staff, &e.voice) == (a.bar, a.staff, &a.voice);
        require(
            left < right
                && same(b)
                && a.grace.is_none()
                && b.grace.is_none()
                && a.chord.is_none()
                && b.chord.is_none()
                && a.at != a.end
                && b.at != b.end
                && events[left as usize..right as usize - 1]
                    .iter()
                    .all(|e| !same(e) || e.chord == Some(left)),
            "beam step: invalid neighbours",
        )?;
        let mut found = self
            .steps
            .iter()
            .enumerate()
            .filter(|(_, (n, w, at, end))| {
                (left as usize..right as usize).contains(n)
                    && (w.bar, w.staff, &w.voice, *at, *end)
                        == (a.bar, a.staff, &a.voice, a.end, b.at)
            });
        let (index, _) = found
            .next()
            .ok_or_else(|| bad(format!("beam step: missing at {} {left} {right}", a.bar)))?;
        require(
            found.next().is_none()
                && !self
                    .used
                    .iter()
                    .any(|(&(k, _, _), &i)| k == level && i == index)
                && self.used.insert((level, left, right), index).is_none(),
            "beam step: ambiguous",
        )
    }
}

// One row per head from the adopted extension writer. Its inherited
// occurrence is distinct from the XML ordinal and from the chord position.
pub type Image = Vec<(u8, String)>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub source: Id,
    pub attack: Id,
    pub fragment: Id,
    pub before: Image,
    pub written: Image,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Witness {
    Inherited((usize, usize)),
    Written(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extension {
    pub origin: Witness,
    pub heads: Vec<Change>,
}
pub enum Passage<'a> {
    Paired(&'a [Vec<WrittenAdvance>; 2]),
    Printed(&'a [WrittenAdvance]),
    Mixed(&'a [WrittenAdvance], &'a [WrittenAdvance]),
}
#[derive(Debug)]
pub struct Proof {
    pub clock: TimeProof,
    pub inventory: Vec<String>,
    pub groups: usize,
    pub edges: usize,
    pub added: usize,
    pub hooks: usize,
    pub changed: usize,
    pub extensions: usize,
    pub steps: usize,
    pub step_edges: usize,
    pub rows: Vec<String>,
    pub display: [Option<Stop>; 3],
    pub checks: Follow,
}
type Key = (Id, Id, Id, usize);
type Edge = (u8, Key, Key);
#[derive(Default)]
struct Graph {
    notes: Map<Key, Id>,
    image: Map<Key, Image>,
    groups: Set<(u8, Vec<Key>)>,
    edges: Set<Edge>,
    hooks: Set<(String, Key)>,
    steps: Map<Edge, usize>,
}
fn graph(snapshot: &Snapshot<'_>, score: &Score) -> Outcome<Graph> {
    let d = Document::parse(snapshot.xml).map_err(|why| bad(why.to_string()))?;
    let mut by_byte = snapshot
        .heads
        .iter()
        .map(|h| (h.bytes.start, h))
        .collect::<Map<_, _>>();
    let mut keys = Map::new();
    let mut g = Graph::default();
    for (i, n) in d
        .descendants()
        .filter(|x| x.has_tag_name("note"))
        .enumerate()
    {
        let id = i as Id + 1;
        let e = score.event(id);
        if e.kind == EventKind::Rest {
            continue;
        }
        let h = by_byte
            .remove(&n.range().start)
            .ok_or_else(|| bad("beam head without witness"))?;
        let key = (h.source, h.attack, h.fragment, h.part);
        require(
            h.bytes == n.range()
                && e.heads == [h.source]
                && keys.insert(id, key).is_none()
                && g.notes.insert(key, id).is_none(),
            "beam identity",
        )?;
        let mut levels = Image::new();
        for b in n.children().filter(|c| c.has_tag_name("beam")) {
            require(
                b.attributes().all(|x| x.name() == "number"),
                "unverified beam attributes",
            )?;
            levels.push((
                num(b.attribute("number").unwrap_or("1"))?,
                leaf(b)?.to_owned(),
            ));
        }
        levels.sort();
        g.image.insert(key, levels);
    }
    require(by_byte.is_empty(), "beam surplus identity")?;
    let key = |id: &Id| keys.get(id).copied().ok_or_else(|| bad("unbound carrier"));
    let trace = score
        .transit
        .as_ref()
        .ok_or_else(|| bad("missing transit"))?;
    for l in &score.links {
        if let LinkKind::Other(k) = &l.kind
            && k.starts_with("hook:")
        {
            require(
                l.events.len() == 1 && g.hooks.insert((k.clone(), key(&l.events[0])?)),
                "duplicate hook",
            )?;
        }
        let LinkKind::Beam(k) = l.kind else { continue };
        let heads = l.events.iter().map(key).collect::<Outcome<Vec<_>>>()?;
        require(
            heads.len() > 1 && g.groups.insert((k, heads.clone())),
            "duplicate beam group",
        )?;
        for (pair, members) in l.events.windows(2).zip(heads.windows(2)) {
            let edge = (k, members[0], members[1]);
            require(
                score.event(pair[0]).bar == score.event(pair[1]).bar && g.edges.insert(edge),
                "invalid beam edge",
            )?;
            if let Some(&j) = trace.used.get(&(k, pair[0], pair[1])) {
                g.steps.insert(edge, j);
            }
        }
    }
    require(trace.used.len() == g.steps.len(), "unused beam step")?;
    verify_levels(&g)?;
    Ok(g)
}

// Reconstruct the complete MusicXML image from the bound edges. A
// secondary edge must belong to the same parent pair. A hook consumes
// no edge on its own level and points into a real lower-level neighbour.
fn verify_levels(g:&Graph)->Outcome<()> {
    let mut incoming=Set::new();
    let mut outgoing=Set::new();
    for &(level,a,b) in &g.edges {
        require((1..=8).contains(&level) && a!=b && g.notes.contains_key(&a) && g.notes.contains_key(&b)
            && outgoing.insert((a,level)) && incoming.insert((b,level)), "branched beam")?;
        require(level==1 || g.edges.contains(&(level-1,a,b)), "orphan secondary beam")?;
    }
    let mut remaining=g.hooks.clone();
    for (key,image) in &g.image {
        for (i,(level,action)) in image.iter().enumerate(){
            require(usize::from(*level)==i+1,"missing beam level")?;
            let pred=incoming.remove(&(*key,*level));
            let succ=outgoing.remove(&(*key,*level));
            let ok=match action.as_str(){
                "begin"=>!pred && succ,
                "continue"=>pred && succ,
                "end"=>pred && !succ,
                "forward hook"|"backward hook" if *level>1 && !pred && !succ=>{
                    let forward=action=="forward hook";
                    let parent=image[i-1].1.as_str();
                    let direction=if forward {"forward"}else{"backward"};
                    (if forward {matches!(parent,"begin"|"continue")}else{matches!(parent,"continue"|"end")})
                        && remaining.remove(&(format!("hook:{level}:{direction}"),*key))
                }
                _=>false,
            };
            require(ok,"beam direction or endpoint")?;
        }
    }
    require(incoming.is_empty() && outgoing.is_empty() && remaining.is_empty(),"unwritten beam edge")
}

fn check_steps(
    earlier: &[(&Graph, &Score); 2],
    graph: &Graph,
    score: &Score,
    rows: &mut Vec<String>,
) -> Outcome<usize> {
    let trace = score
        .transit
        .as_ref()
        .ok_or_else(|| bad("missing cursor chart"))?;
    let mut steps = Set::new();
    for (&(level, l, r), &index) in &graph.steps {
        let (_, w, at, end) = &trace.steps[index];
        for &(g, old) in earlier {
            let a = old.event(g.notes[&l]);
            let b = old.event(g.notes[&r]);
            let rests = groups::beam_rests(&old.events, a, b)
                .ok_or_else(|| bad("beam step: no original gap"))?;
            let [id] = rests.as_slice() else {
                return Err(bad("beam step: no single original rest"));
            };
            let rest = old.event(*id);
            require(
                (rest.bar, rest.staff, &rest.voice, rest.at, rest.end)
                    == (w.bar, w.staff, &w.voice, *at, *end),
                "beam step: earlier rest changed",
            )?;
        }
        steps.insert(index);
        rows.push(format!("step bar={} staff={} voice={} level={level} left={l:?} right={r:?} bytes={}..{} at={} end={} unit={}",
            w.bar,w.staff,w.voice,w.bytes.start,w.bytes.end,w.at,w.end,w.unit));
    }
    Ok(steps.len())
}

fn extensions(
    g: &Graph,
    print: &Graph,
    installed: &[Extension],
    rows: &mut Vec<String>,
) -> Outcome<usize> {
    require(
        g.edges.is_subset(&print.edges) && g.hooks == print.hooks,
        "lost original edge or hook",
    )?;
    let mut owners = Map::new();
    let mut ids = Set::new();
    let mut claims = Set::new();
    for c in installed {
        require(ids.insert(c.origin), "repeated extension receipt")?;
        let mut keys = vec![];
        for h in &c.heads {
            // The extension writer owns unsplit occurrences. An additional
            // projection of the same fragment would need a finer receipt.
            let k = (h.source, h.attack, h.fragment, 0);
            let mut matching = g.notes.range(k..=(k.0, k.1, k.2, usize::MAX));
            require(
                matching.next().is_some_and(|(key, _)| *key == k)
                    && matching.next().is_none()
                    && g.image.get(&k) == Some(&h.before)
                    && print.image.get(&k) == Some(&h.written)
                    && owners.insert(k, c.origin).is_none(),
                "changed or repeated extension member",
            )?;
            keys.push(k);
        }
        require(
            print.groups.contains(&(1, keys.clone()))
                && keys.windows(2).any(|p| g.edges.contains(&(1, p[0], p[1]))),
            "extension without original edge",
        )?;
        // Do not accept a guessed origin or a merge of old groups. The
        // earlier group must be one closed, contiguous subchain and every
        // extra head must have been free on all levels.
        let prior = keys
            .iter()
            .copied()
            .filter(|k| !g.image[k].is_empty())
            .collect::<Vec<_>>();
        require(
            prior.len() >= 2
                && prior.len() < keys.len()
                && keys.windows(prior.len()).any(|p| p == prior)
                && g.groups.contains(&(1, prior)),
            "no unique prior written group",
        )?;
        let mut added = 0;
        for pair in keys.windows(2) {
            for level in 1..=8 {
                let edge = (level, pair[0], pair[1]);
                if print.edges.contains(&edge) && !g.edges.contains(&edge) {
                    require(claims.insert(edge), "duplicated beam addition")?;
                    added += 1;
                }
            }
        }
        require(added > 0, "empty extension")?;
        rows.push(format!(
            "extension owner={:?} heads={keys:?} added={added}",
            c.origin
        ));
    }
    let changes = g
        .image
        .iter()
        .filter(|(k, v)| print.image.get(*k) != Some(*v))
        .map(|(k, _)| *k)
        .collect::<Vec<_>>();
    if let Some(k) = changes.iter().find(|k| !owners.contains_key(*k)) {
        return Err(bad(format!(
            "missing adopted extension at {k:?} before={:?} after={:?}",
            g.image[k], print.image[k]
        )));
    }
    require(
        print.edges.difference(&g.edges).copied().eq(claims),
        "unbound beam addition",
    )?;
    Ok(changes.len())
}

struct Course {
    scores: [Score;3],
    graphs: [Graph;3],
    clock: TimeProof,
    rows: Vec<String>,
    changed: usize,
    steps: usize,
}

#[path="satz_z1_printed.rs"]
mod printed;
pub use printed::{mixed_course, direct_printed, Printed, SectionKey, printed_course, section_course};

// One actual PDF input. No synthetic third writer and no scene permission.
// A changed voice can only carry a beam from the original source graph.
pub fn direct_master_source(
    source:&[Source], origin:&Snapshot<'_>, master:&Snapshot<'_>, committed:&[u8],
    steps:&[WrittenAdvance], label:impl Fn(Id,&str)->bool,
    stems:Option<&super::stem_course::MasterPass<'_>>
)->Outcome<(TimeProof,usize,Vec<String>)>{
    require(master.xml.as_bytes()==committed,"different committed master")?;
    let (a,orig)=origin.index()?;
    let (b,target)=master.index()?;
    require(orig==target && parts(origin)==parts(master),"direct source lineage")?;
    let input=Input{source:source.to_vec(), master_xml:origin.xml.to_owned(),print_xml:master.xml.to_owned(),
        warnings:Vec::new(),bindings:a.iter().map(|(&id,notes)| Binding{source:id,master_notes:notes.clone(),
            print_notes:b[&id].clone()}).collect()};
    let first=bind_source(read::beam_course(origin.xml,Map::new(),&[],false)?,&input,false)?;
    let edges=from_original(&first,&b)?;
    let current=bind_source(read::beam_course(master.xml,edges,steps,false)?,&input,true)?;
    for score in [&first,&current] {
        require(score.transit.as_ref().is_some_and(|t|t.display.is_none() && t.used.is_empty()),
            "unresolved display or beam across a cursor")?;
    }
    let clock=time_proof::check(&first,&current)?;
    let left=graph(origin,&first)?;
    let right=graph(master,&current)?;
    require(left.notes.keys().eq(right.notes.keys()) && left.image==right.image
        && left.groups==right.groups && left.hooks==right.hooks,"changed direct beams")?;
    let parents=|score:&Score,g:&Graph|->Outcome<Map<Key,Key>>{
        let keys=g.notes.iter().map(|(key,id)|(*id,*key)).collect::<Map<_,_>>();
        g.notes.iter().filter_map(|(key,id)|score.event(*id).chord.map(|parent|
            keys.get(&parent).copied().map(|host|(*key,host)).ok_or_else(||bad("direct chord parent")))).collect()
    };
    require(parents(&first,&left)?==parents(&current,&right)?,"direct chord change")?;
    for (key,&id) in &left.notes{
        let x=first.event(id);
        let y=current.event(right.notes[key]);
        require(x.voice==y.voice || label(key.0,&y.voice),"unbound direct voice")?;
    }
    let rows=read::readings::direct_inventory(origin,master,&first,&current,stems);
    Ok((clock,right.groups.len(),rows))
}

fn replay(
    source: &[Source],
    snapshots: [&Snapshot<'_>; 3],
    path: Passage<'_>,
    installed: &[Extension],
    label: impl Fn(Id, &str) -> bool,
) -> Outcome<Course> {
    let [origin, master, print] = snapshots;
    let (a, orig) = origin.index()?;
    let (b, m) = master.index()?;
    let (c, p) = print.index()?;
    require(
        orig == m && m == p && parts(origin) == parts(master) && parts(master) == parts(print),
        "beam lineage",
    )?;
    let mixed=matches!(path,Passage::Mixed(..));
    let (first, second, neutral) = match path {
        Passage::Mixed(left,right)=>{
            require(!left.is_empty() && right.len()>left.len(),"missing mixed clocks")?;
            (left,right,true)
        }
        Passage::Printed(steps) => {
            require(!steps.is_empty(), "no adopted cursor")?;
            (&[][..], steps, true)
        }
        Passage::Paired(pair) => {
            require(
                pair[0].len() == pair[1].len()
                    && pair[0].iter().zip(&pair[1]).all(|(x, y)| {
                        (x.bar, x.unit, x.at, x.end, x.staff, &x.voice)
                            == (y.bar, y.unit, y.at, y.end, y.staff, &y.voice)
                    }),
                "beam cursor pair",
            )?;
            (pair[0].as_slice(), pair[1].as_slice(), false)
        }
    };
    let bind = |s: Score, index: &Index| {
        let input = Input {
            source: source.to_vec(),
            master_xml: String::new(),
            print_xml: String::new(),
            warnings: Vec::new(),
            bindings: index
                .iter()
                .map(|(&id, notes)| Binding {
                    source: id,
                    master_notes: notes.clone(),
                    print_notes: vec![],
                })
                .collect(),
        };
        bind_source(s, &input, false)
    };
    let initial = bind(read::beam_course(origin.xml, Map::new(), &[], false)?, &a)?;
    let next =
        |xml: &str, index: &Index, steps: &[WrittenAdvance], private: bool, original: bool| {
            let edges = if original {
                from_original(&initial, index)?
            } else {
                Map::new()
            };
            if mixed && private {return bind(read::mixed_beams(xml,edges,steps)?,index)}
            bind(read::beam_course(xml, edges, steps, private)?, index)
        };
    let mid = next(master.xml, &b, first, false, true)?;
    let out = next(print.xml, &c, second, neutral, installed.is_empty())?;
    time_proof::check(&initial, &mid)?;
    let clock = time_proof::check(&initial, &out)?;
    let left = graph(origin, &initial)?;
    let center = graph(master, &mid)?;
    let right = graph(print, &out)?;
    require(
        left.notes.keys().eq(center.notes.keys())
            && left.notes.keys().eq(right.notes.keys())
            && left.image == center.image
            && left.groups == center.groups
            && left.hooks == center.hooks,
        "master beam change",
    )?;
    for (key, &id) in &left.notes {
        let x = initial.event(id);
        let y = mid.event(center.notes[key]);
        let z = out.event(right.notes[key]);
        let parent = |s: &Score, e: &Event| e.chord.map(|i| s.event(i).heads.clone());
        require(
            (x.voice == y.voice || label(key.0, &y.voice))
                && y.voice == z.voice
                && parent(&initial, x) == parent(&mid, y)
                && parent(&mid, y) == parent(&out, z),
            "beam lane or chord changed",
        )?;
    }
    // A source id can span several tied fragments. Compare the exact
    // parent occurrence of every chord member as well as the source.
    let parents=|score:&Score,g:&Graph|->Outcome<Map<Key,Key>>{
        let keys=g.notes.iter().map(|(key,id)|(*id,*key)).collect::<Map<_,_>>();
        g.notes.iter().filter_map(|(key,id)|score.event(*id).chord.map(|parent|
            keys.get(&parent).copied().map(|host|(*key,host)).ok_or_else(||bad("missing chord parent")))).collect()
    };
    let hosts=parents(&initial,&left)?;
    require(hosts==parents(&mid,&center)? && hosts==parents(&out,&right)?,"changed chord occurrence")?;
    let mut rows = Vec::new();
    let steps = check_steps(
        &[(&left, &initial), (&center, &mid)],
        &right,
        &out,
        &mut rows,
    )?;
    let changed = extensions(&left, &right, installed, &mut rows)?;
    Ok(Course { scores:[initial,mid,out], graphs:[left,center,right], clock, rows, changed, steps })
}

pub fn verify_beam_course(
    source:&[Source], warnings:&[String], snapshots:[&Snapshot<'_>;3],
    path:Passage<'_>, installed:&[Extension], label:impl Fn(Id,&str)->bool,
)->Outcome<Proof>{
    verify_with_stems(source,warnings,snapshots,path,installed,None,label)
}

pub fn verify_with_stems(
    source: &[Source],
    warnings: &[String],
    snapshots: [&Snapshot<'_>; 3],
    path: Passage<'_>,
    installed: &[Extension],
    stems: Option<&super::stem_course::MasterPass<'_>>,
    label: impl Fn(Id, &str) -> bool,
) -> Outcome<Proof> {
    let (first,second)=match &path {
        Passage::Mixed(left,right)=>(*left,*right),
        Passage::Printed(steps)=>(&[][..],*steps),
        Passage::Paired(pair)=>(pair[0].as_slice(),pair[1].as_slice()),
    };
    let Course{ scores:[initial,mid,out], graphs:[left,center,right],clock,rows,changed,steps }=
        replay(source,snapshots,path,installed,&label)?;
    let checks = follow(
        snapshots,
        [&initial, &mid, &out],
        [first, second],
        source,
        warnings,
        label,
        [&center, &right],
    );
    // replay has already required exact owner claims for the edge difference,
    // including the upper levels. Carry their identities into the census.
    let additions=right.edges.difference(&center.edges)
        .map(|&(level,x,y)| (level,center.notes[&x],center.notes[&y])).collect();
    let inventory=read::verified_inventory(snapshots,[&initial,&mid,&out],stems,additions);
    let display = [initial, mid, out].map(|s| s.transit.and_then(|t| t.display));
    Ok(Proof {
        clock,
        inventory,
        groups: right.groups.len(),
        edges: left.edges.len(),
        added: right.edges.len() - left.edges.len(),
        hooks: right.hooks.len(),
        changed,
        extensions: installed.len(),
        steps,
        step_edges: right.steps.len(),
        rows,
        checks,
        display,
    })
}

// This borrow cannot be detached from its exact checked plan.
pub(crate) struct Reading<'a> {
    pub(crate) plan: &'a Plan,
    pub(crate) trace: &'a Transit,
    pub(crate) projected: bool,
}
#[cfg(test)]
pub(crate) fn projected_metrics_for_test(
    plan: &Plan,
    style: &Style,
) -> Outcome<(Metrics, Vec<crate::z2::GlyphUse>)> {
    let trace = Transit::default();
    let proof = Reading {
        plan,
        trace: &trace,
        projected: true,
    };
    crate::z2::measure_inner(plan, style, &Map::new(), Some(&proof))
}
impl Reading<'_> {
    pub(crate) fn confirms(&self, plan: &Plan, level: u8, left: Id, right: Id) -> bool {
        std::ptr::eq(plan, self.plan) && self.trace.used.contains_key(&(level, left, right))
    }
}
#[derive(Debug)]
pub struct Follow {
    pub intervals: Option<Outcome<IntervalReview>>,
    pub frame: Option<Outcome<(usize, usize, usize)>>,
    pub origin_master: Outcome<()>,
    pub silence: Outcome<()>,
    pub sequence: [Outcome<()>; 2],
    pub geometry: [Outcome<(usize, usize)>; 2],
}
// A print-only advance and a lane-aligned rest are different objects.
// Verify the time interval at all three writers. Do not fabricate a master
// advance, a visible sign, or a justification for suppressing silence.
type IntervalReview = ([usize; 3], Outcome<()>);
fn interval_chain(
    [o, m, p]: [&Snapshot<'_>; 3],
    [a, b, c]: [&Score; 3],
    receipts: &[WrittenAdvance],
) -> Outcome<IntervalReview> {
    let source = rests(a, o.xml, &[])?;
    let master = rests(b, m.xml, &[])?;
    let printed = rests(c, p.xml, &[])?;
    let transit = c
        .transit
        .as_ref()
        .ok_or_else(|| bad("absent cursor evidence"))?;
    require(
        !receipts.is_empty() && transit.steps.len() == receipts.len(),
        "missing print-only receipt",
    )?;
    let mut matched = Set::new();
    let mut counts = [0; 3];
    for ((_, w, start, end), adopted) in transit.steps.iter().zip(receipts) {
        require(
            w.bytes == adopted.bytes
                && (w.at, w.end, w.unit, w.bar, w.staff, &w.voice)
                    == (
                        adopted.at,
                        adopted.end,
                        adopted.unit,
                        adopted.bar,
                        adopted.staff,
                        &adopted.voice,
                    ),
            "changed print-only receipt",
        )?;
        let lane = (w.bar, w.staff, w.voice.clone());
        let mut positions = [0; 2];
        for (i, stage) in [&source, &master].iter().enumerate() {
            let mut candidates = stage
                .get(&lane)
                .into_iter()
                .flatten()
                .enumerate()
                .filter(|(_, r)| !r.advance && r.at == *start && r.end == *end);
            let (j, _) = candidates
                .next()
                .ok_or_else(|| bad("missing earlier rest"))?;
            require(candidates.next().is_none(), "ambiguous earlier rest")?;
            positions[i] = j;
        }
        let [i, j] = positions;
        require(
            source[&lane][i] == master[&lane][j] && matched.insert((lane, j)),
            "changed or repeated earlier rest",
        )?;
        let less = |u: Time, v: Time| {
            i128::from(u.num) * i128::from(v.den) < i128::from(v.num) * i128::from(u.den)
        };
        require(
            less(*start, *end)
                && !c.events.iter().any(|e| {
                    e.bar == w.bar
                        && e.staff == w.staff
                        && e.voice == w.voice
                        && less(e.at, e.end)
                        && less(e.at, *end)
                        && less(*start, e.end)
                }),
            "occupied cursor interval",
        )?;
        let mut through = *start;
        while less(through, *end) {
            let Some(next) = c
                .events
                .iter()
                .filter(|e| {
                    e.bar == w.bar
                        && e.visible
                        && !e.heads.is_empty()
                        && !less(through, e.at)
                        && less(through, e.end)
                })
                .map(|e| e.end)
                .reduce(|x, y| if less(x, y) { y } else { x })
            else {
                break;
            };
            through = next;
        }
        let kind = if covered(c, w.bar, w.staff, *start, *end) {
            0
        } else if !less(through, *end) {
            1
        } else {
            2
        };
        counts[kind] += 1;
    }
    // The remaining visible spans are checked against the actual printed
    // pauses. This is a separate obligation from coverage by sounding heads.
    let mut retained = master;
    retained.retain(|lane, row| {
        let mut index = 0;
        row.retain(|_| {
            let keep = !matched.contains(&(lane.clone(), index));
            index += 1;
            keep
        });
        !row.is_empty()
    });
    let visible = (|| {
        require(retained.keys().eq(printed.keys()),"changed visible lanes")?;
        for (lane,row) in &retained {
            printed::compare_lane(c,lane,row,&printed[lane])?;
        }
        Ok(())
    })();
    Ok((counts, visible))
}

// Read-only evidence tied to the exact three documents of replay.
// No retirement can be inferred from a missing or anonymous cursor.
#[derive(Default)]
pub(in crate::z1) struct RestEvidence {
    pub(in crate::z1) renamed:Map<Id,String>,
    pub(in crate::z1) repartitioned:Set<Id>,
}

pub(in crate::z1) fn rest_evidence(docs:[&Snapshot<'_>;3],scores:[&Score;3])->RestEvidence{
    let mut result=RestEvidence::default();
    let [a,b,c]=scores;
    let [o,m,p]=docs;
    if docs.iter().any(|d|Document::parse(d.xml).map_or(true,|doc|
        doc.descendants().any(|n|n.has_tag_name("forward")))){return result}
    let Ok(mid)=rests(b,m.xml,&[]) else{return result};
    let mut aligned=Score{bars:a.bars.clone(),events:a.events.clone(),..Score::default()};
    if bind_silent_members(&mut aligned,b).is_ok()
        && rests(&aligned,o.xml,&[]).is_ok_and(|r|r==mid){
        for (old,new) in a.events.iter().zip(&aligned.events){
            if old.kind==EventKind::Rest && old.voice!=new.voice{
                result.renamed.insert(old.id,new.voice.clone());
            }
        }
    }
    let Ok(end)=rests(c,p.xml,&[]) else{return result};
    let mut invalid=Set::new();
    for key in mid.keys().chain(end.keys()).collect::<Set<_>>(){
        let (Some(left),Some(right))=(mid.get(key),end.get(key)) else{
            invalid.insert(key.0);continue;
        };
        if printed::compare_lane(c,key,left,right).is_err(){
            invalid.insert(key.0);
        }else if left.len()!=right.len(){result.repartitioned.insert(key.0);}
    }
    result.repartitioned.retain(|bar|!invalid.contains(bar));
    result
}

fn follow(
    docs: [&Snapshot<'_>; 3],
    scores: [&Score; 3],
    proofs: [&[WrittenAdvance]; 2],
    source: &[Source],
    warnings: &[String],
    label: impl Fn(Id, &str) -> bool,
    groups: [&Graph; 2],
) -> Follow {
    let [o, m, p] = docs;
    let [a, b, c] = scores;
    let mut counts = [0; 4];
    let notation = match [a, b]
        .iter()
        .find_map(|s| s.transit.as_ref()?.display.clone())
    {
        Some(reason) => Err(reason),
        None => compare_notes(a, b, b, &label, &mut counts),
    };
    let silence = (|| -> Outcome<()> {
        let middle = rests(b, m.xml, proofs[0])?;
        let mut aligned;
        let left=if proofs[0].is_empty() && notation.is_ok(){
            aligned=Score{bars:a.bars.clone(),events:a.events.clone(),..Score::default()};
            bind_rests(&mut aligned,b,&middle)?;
            &aligned
        }else{a};
        compare_rests(left, b, &rests(left, o.xml, &[])?, &middle, false, &mut counts)?;
        compare_rests(
            b,
            c,
            &middle,
            &rests(c, p.xml, proofs[1])?,
            true,
            &mut counts,
        )
    })();
    let intervals = (proofs[0].is_empty() && !proofs[1].is_empty())
        .then(|| interval_chain(docs, scores, proofs[1]));
    let mut frame = None;
    let mut local = |score: &Score,
                     snap: &Snapshot<'_>,
                     graph: &Graph,
                     advances: &[WrittenAdvance]|
     -> Outcome<_> {
        let trace = score
            .transit
            .as_ref()
            .ok_or_else(|| bad("beam chart missing"))?;
        if let Some(why) = &trace.display {
            return Err(why.clone());
        }
        let (master, _) = m.index()?;
        let (target, _) = snap.index()?;
        let bindings = master
            .into_iter()
            .map(|(id, notes)| Binding {
                source: id,
                master_notes: notes,
                print_notes: target[&id].clone(),
            })
            .collect();
        let approved = graph
            .groups
            .iter()
            .map(|(level, keys)| BeamGroup {
                level: *level,
                members: keys.iter().map(|key| key.0).collect(),
            })
            .collect::<Vec<_>>();
        let plan = Plan {
            shared_stems: Default::default(),
            source: source.to_vec(),
            bindings,
            measures: score.bars.clone(),
            events: score.events.clone(),
            links: score.links.clone(),
            warnings: warnings.to_vec(),
            master_xml: m.xml.into(),
            print_xml: snap.xml.into(),
        };
        let owners = beam_owners(&plan, &approved)?;
        require(
            owners.len() == approved.len() && trace.steps.len() <= advances.len(),
            "incomplete group replay",
        )?;
        let mut audit = Audit {
            failures: vec![],
            unverified: vec![],
        };
        let membership = approved
            .iter()
            .map(|g| (g.level, g.members.iter().map(|&id| vec![id]).collect()))
            .collect::<Vec<_>>();
        crate::z6::beams(&mut audit, &plan, &membership);
        require(
            audit.failures.is_empty() && audit.unverified.is_empty(),
            "beam audit",
        )?;
        let reading = Reading {
            plan: &plan,
            trace,
            projected: intervals.is_some() || groups[0].image != groups[1].image,
        };
        let measures = crate::z2::probe_bound(&reading, &owners)?;
        if measures.is_ok() && std::ptr::eq(score, c) && reading.projected {
            frame = Some(crate::satz_druck::inspect_frame(&reading, &owners));
        }
        Ok(measures)
    };
    let split = |result: Outcome<Outcome<_>>| match result {
        Err(why) => (Err(why.clone()), Err(why)),
        Ok(value) => (Ok(()), value),
    };
    let (u, x) = split(local(b, m, groups[0], proofs[0]));
    let (v, y) = split(local(c, p, groups[1], proofs[1]));
    Follow {
        intervals,
        frame,
        origin_master: notation,
        silence,
        sequence: [u, v],
        geometry: [x, y],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example_beam_transit(offset: u16, repeat: bool, change: u8) -> Outcome<Proof> {
        let mut sources = vec![];
        let mut prior = String::from("<score-partwise><part>");
        let mut output = prior.clone();
        let mut edits = vec![];
        let mut advances = vec![];
        let levels = |s: &str| {
            if s.is_empty() {
                vec![]
            } else {
                vec![(1, s.to_string()), (2, s.to_string())]
            }
        };
        let bar = |i: u16| {
            format!(
                r#"<measure number="{}"><attributes><divisions>4</divisions><key><fifths>0</fifths></key><time><beats>1</beats><beat-type>4</beat-type></time><clef><sign>G</sign><line>2</line></clef></attributes>"#,
                offset + i + 1
            )
        };
        let note = |image: &Image| {
            let beams = image
                .iter()
                .map(|(level, edge)| format!(r#"<beam number="{level}">{edge}</beam>"#))
                .collect::<String>();
            format!(
                "<note><pitch><step>C</step><octave>5</octave></pitch><duration>1</duration><voice>1</voice><type>16th</type><stem>up</stem><staff>1</staff>{beams}</note>"
            )
        };
        let pause = "<note><rest/><duration>1</duration><voice>1</voice><type>16th</type><staff>1</staff></note>";
        let step = "<forward><duration>1</duration></forward>";
        let mut ids = Vec::new();
        for j in 0..=u16::from(repeat) {
            prior += &bar(j);
            output += &bar(j);
            let mut heads = vec![];
            for (at, before, after) in [
                (0, "begin", "begin"),
                (1, "end", "continue"),
                (3, "", "end"),
            ] {
                let id = sources.len() as Id + 1;
                ids.push(id);
                let start = i64::from(j) * 4 + at;
                sources.push(Source {
                    id,
                    onset: Time::new(start, 4)?,
                    end: Time::new(start + 1, 4)?,
                    midi: 72,
                    inactive: None,
                });
                prior += &note(&levels(before));
                output += &note(&levels(after));
                heads.push(Change {
                    source: id,
                    attack: id,
                    fragment: id,
                    before: levels(before),
                    written: levels(after),
                });
                if at == 1 {
                    prior += pause;
                    let begin = output.len();
                    output += step;
                    advances.push(WrittenAdvance {
                        bytes: begin..output.len(),
                        bar: Id::from(j) + 1,
                        at: 2,
                        end: 3,
                        unit: 4,
                        staff: 1,
                        voice: "1".into(),
                    });
                }
            }
            edits.push(Extension {
                origin: Witness::Inherited((usize::from(j), 0)),
                heads,
            });
            prior += "</measure>";
            output += "</measure>";
        }
        prior += "</part></score-partwise>";
        output += "</part></score-partwise>";
        let mut master = prior.clone();
        match change {
            1 => edits.clear(),
            2 => edits.push(edits[0].clone()),
            3 => edits[0].heads[0].attack += 1,
            4 => edits[0].heads[1].before.clear(),
            5 => {
                edits[0].heads[2].written.pop();
            }
            6 => edits[0].heads.swap(0, 1),
            7 => advances[0].bytes.start += 1,
            8 => advances[0].at += 1,
            9 => advances[0].voice = "2".into(),
            10 => {
                advances.pop();
            }
            11 => advances.push(advances[0].clone()),
            12 => master = master.replacen("<rest/>", "<rest/><dot/>", 1),
            13 => output = output.replacen("continue</beam>", "end</beam>", 1),
            14 => edits[0].origin = Witness::Written(0),
            15 => sources[0].midi += 1,
            16 => {
                prior = prior
                    .replacen("<rest/>", "<rest print-object=\"no\"/>", 1)
                    .replace(
                        "<note><rest print-object=\"no\"/>",
                        "<note print-object=\"no\"><rest/>",
                    )
            }
            17 => edits[0].heads[2].fragment += 1,
            18 => output = output.replacen("number=\"2\">end", "number=\"2\">begin", 1),
            19 => advances[0].staff = 2,
            21|23=>{
                for xml in [&mut master,&mut output]{
                    *xml=xml.replace("<voice>1</voice>","<voice>2</voice>")
                        .replace("<step>C</step><octave>5</octave>","<step>B</step><alter>1</alter><octave>4</octave>");
                }
                // The neutral step belongs to the old lane. A writer must
                // prove that exact earlier rest even if all heads moved.
                if change==23 {advances[0].voice="2".into();}
            }
            24|25=>{
                for xml in [&mut master,&mut output]{
                    *xml=xml.replace("<step>C</step><octave>5</octave>","<step>B</step><alter>1</alter><octave>4</octave>");
                }
                if change==25{output=output.replacen("<alter>1","<alter>0",1);}
            }
            _ => (),
        }
        if matches!(change,21|23|24|25) {
            let at=output.find(step).unwrap();
            advances[0].bytes=at..at+step.len();
        }
        let heads = |xml: &str| {
            Document::parse(xml)
                .unwrap()
                .descendants()
                .filter(|n| n.has_tag_name("note") && n.children().any(|c| c.has_tag_name("pitch")))
                .zip(ids.iter().copied())
                .map(|(n, id)| HeadReceipt {
                    source: id,
                    attack: id,
                    fragment: id,
                    part: 0,
                    bytes: n.range(),
                })
                .collect::<Vec<_>>()
        };
        let snapshots = [prior.as_str(), master.as_str(), output.as_str()].map(|xml| Snapshot {
            xml,
            heads: heads(xml),
        });
        let [a, b, c] = &snapshots;
        assert!(printed_groups(&sources, a, c, &advances).is_err());
        let passage = if change == 20 {
            Passage::Paired(&[vec![], vec![]])
        } else {
            Passage::Printed(&advances)
        };
        verify_beam_course(&sources, &[], [a, b, c], passage, &edits, |_, v| change==23 && v=="2")
    }
    #[test]
    fn exact_silent_span_has_no_ink_and_may_support_two_levels() -> Outcome<()> {
        for offset in [0, 39] {
            for change in [0, 14] {
                let p = example_beam_transit(offset, false, change)?;
                assert_eq!(
                    (p.steps, p.step_edges, p.edges, p.added, p.groups, p.changed),
                    (1, 2, 2, 2, 2, 2)
                );
                assert_eq!(p.checks.sequence, [Ok(()), Ok(())]);
                assert!(p.checks.silence.is_err());
                assert_eq!(p.checks.intervals, Some(Ok(([0, 0, 1], Ok(())))));
            }
        }
        Ok(())
    }
    #[test]
    fn duplication_is_local_to_occurrences() -> Outcome<()> {
        let p = example_beam_transit(49, true, 0)?;
        assert_eq!((p.steps, p.step_edges, p.extensions, p.added), (2, 4, 2, 4));
        assert_eq!(p.checks.intervals, Some(Ok(([0, 0, 2], Ok(())))));
        for change in [1, 2, 6, 9, 10, 11, 18, 19] {
            assert!(example_beam_transit(49, true, change).is_err(), "{change}");
        }
        Ok(())
    }
    #[test]
    fn altered_claims_and_cursors_fail_closed() {
        for n in [0, 12] {
            for change in (1..=20).filter(|k| *k != 14) {
                assert!(
                    example_beam_transit(n, false, change).is_err(),
                    "mutation {change}"
                );
            }
        }
    }
    #[test]
    fn exact_edges_and_hooks_must_have_one_parent() {
        let a=(1,1,1,0);
        let b=(2,2,2,0);
        let c=(3,3,3,0);
        let mut g=Graph::default();
        g.notes.extend([(a,1),(b,2),(c,3)]);
        g.edges.insert((1,a,b));
        g.image.insert(a,vec![(1,"begin".into()),(2,"forward hook".into())]);
        g.image.insert(b,vec![(1,"end".into())]);
        g.image.insert(c,vec![]);
        g.hooks.insert(("hook:2:forward".into(),a));
        verify_levels(&g).unwrap();
        g.edges.insert((2,a,c));
        assert!(verify_levels(&g).is_err());
        g.edges.remove(&(2,a,c));
        g.edges.insert((1,a,c));
        assert!(verify_levels(&g).is_err());
        g.edges.remove(&(1,a,c));
        g.image.get_mut(&a).unwrap()[1].1="backward hook".into();
        assert!(verify_levels(&g).is_err());
        g.image.get_mut(&a).unwrap().pop();
        assert!(verify_levels(&g).is_err());
    }

    #[test]
    fn only_a_bound_replay_can_explain_spelling_and_beam_differences() {
        for offset in [0,19] {
            let proof=example_beam_transit(offset,false,24).unwrap();
            let proved=|s:&str|proof.inventory.iter().filter(|r|r.contains("\tBelegt\t") && r.contains(s)).count();
            assert_eq!(proved("Tonbezeichnung"),3);
            assert_eq!(proved("Kopfform"),2);
            assert!(proof.inventory.iter().any(|r|r.contains("\tSperre\t") && r.contains("Vorschub")));
            for n in [21,23,25] {assert!(example_beam_transit(offset,false,n).is_err(),"{n}");}
        }
    }

}
