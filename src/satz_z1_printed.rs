//! Live proof for advances owned solely by the print writer.
//! Neither the old diagnostic summary nor a fabricated master advance is an input.
use super::*;

pub struct Printed {
    input: Input,
    plan: Plan,
    groups: Map<Id, Vec<Id>>,
    beams: Vec<BeamGroup>,
    trace: Transit,
}
impl Printed {
    /// Immutable notation and occurrence coordinates for geometry observation only.
    pub fn observation_plan(&self) -> &Plan { &self.plan }

    pub(crate) fn reading(&self) -> Reading<'_> {
        Reading {
            plan: &self.plan,
            trace: &self.trace,
            projected: true,
        }
    }
    pub(crate) fn inputs(&self) -> (&Input, &Map<Id, Vec<Id>>, &[BeamGroup]) {
        (&self.input, &self.groups, &self.beams)
    }
}
fn earlier(a: Time, b: Time) -> bool {
    i128::from(a.num) * i128::from(b.den) < i128::from(b.num) * i128::from(a.den)
}
fn cover(s: &Score, lane: &Lane, mut at: Time, end: Time) -> Outcome<()> {
    require(earlier(at, end), "empty retired rest")?;
    while earlier(at, end) {
        at = s
            .events
            .iter()
            .filter(|e| {
                e.visible
                    && e.bar == lane.0
                    && e.staff == lane.1
                    && e.voice != lane.2
                    && e.grace.is_none()
                    && (e.kind == EventKind::Rest || !e.heads.is_empty())
                    && !earlier(at, e.at)
                    && earlier(at, e.end)
            })
            .map(|e| e.end)
            .reduce(|x, y| if earlier(x, y) { y } else { x })
            .ok_or_else(|| bad(format!("uncovered print cursor {lane:?} at {at:?}")))?;
    }
    Ok(())
}
// Walk both partitions until their next common boundary. A neutral
// forward must own one original rest or an unbroken run of whole ones.
// It cannot split a rest or take part in a many-to-many regrouping.
fn piece<'a>(row: &'a [Span], index: &mut usize, at: Time) -> Outcome<&'a Span> {
    let v = row
        .get(*index)
        .ok_or_else(|| bad("missing rest component"))?;
    require(v.at == at && earlier(at, v.end), "shifted or empty rest")?;
    *index += 1;
    Ok(v)
}
fn extend(row: &[Span], index: &mut usize, at: Time) -> Outcome<Time> {
    let next = piece(row, index, at)?;
    require(
        !next.advance && !next.value.ends_with("#measure"),
        "unbound cursor or measure rest",
    )?;
    Ok(next.end)
}
pub(super) fn compare_lane(s: &Score, key: &Lane, old: &[Span], now: &[Span]) -> Outcome<()> {
    let (mut i, mut j) = (0, 0);
    let mut previous = None;
    while let Some(first) = old.get(i) {
        let start = first.at;
        require(
            previous.is_none_or(|end| !earlier(start, end)),
            "overlapping partitions",
        )?;
        let left = piece(old, &mut i, start)?;
        let right = piece(now, &mut j, start)?;
        require(!left.advance, "unexpected earlier cursor")?;
        let (mut a, mut b) = (left.end, right.end);
        if right.advance {
            while earlier(a, b) {
                a = extend(old, &mut i, a)?;
            }
            require(
                a == b && !occupied(s, key, start, a),
                "unbound or occupied retirement",
            )?;
            cover(s, key, start, a)?;
        } else if a == b {
            require(left.value == right.value, "changed rest value")?;
        } else {
            // A whole-measure rest can be the sole span on one side,
            // never a component of a longer row.
            require(
                (!left.value.ends_with("#measure") || old.len() == 1)
                    && (!right.value.ends_with("#measure") || now.len() == 1),
                "measure boundary",
            )?;
            while a != b {
                if earlier(a, b) {
                    a = extend(old, &mut i, a)?;
                } else {
                    b = extend(now, &mut j, b)?;
                }
            }
            require(
                !s.events.iter().any(|e| {
                    (e.bar, e.staff, &e.voice) == (key.0, key.1, &key.2)
                        && !e.heads.is_empty()
                        && earlier(e.at, a)
                        && earlier(start, e.end)
                }),
                "non-silent partition",
            )?;
        }
        previous = Some(a);
    }
    require(j == now.len(), "extra rest")
}
fn silence(docs: [&Snapshot<'_>; 3], scores: [&Score; 3], proof: &[WrittenAdvance]) -> Outcome<()> {
    let [a, b, c] = scores;
    let old = rests(a, docs[0].xml, &[])?;
    let mid = rests(b, docs[1].xml, &[])?;
    require(old == mid, "master rest changed")?;
    let mut new = rests(c, docs[2].xml, &[])?;
    let tr = c
        .transit
        .as_ref()
        .ok_or_else(|| bad("missing cursor chart"))?;
    require(
        proof.len() == tr.steps.len(),
        "incomplete cursor population",
    )?;
    for ((_, w, start, end), x) in tr.steps.iter().zip(proof) {
        require(
            w.bytes == x.bytes
                && (w.at, w.end, w.unit, w.bar, w.staff, &w.voice)
                    == (x.at, x.end, x.unit, x.bar, x.staff, &x.voice),
            "different print receipt",
        )?;
        let key = (w.bar, w.staff, w.voice.clone());
        require(
            !c.events.iter().any(|e| {
                e.bar == w.bar
                    && e.staff == w.staff
                    && e.voice == w.voice
                    && earlier(e.at, e.end)
                    && earlier(e.at, *end)
                    && earlier(*start, e.end)
            }),
            "occupied print cursor",
        )?;
        new.entry(key).or_default().push(Span {
            at: *start,
            end: *end,
            advance: true,
            value: String::new(),
            display: String::new(),
        });
    }
    require(mid.keys().eq(new.keys()), "rest lanes")?;
    for (lane, row) in &mut new {
        row.sort_by(|x, y| {
            (i128::from(x.at.num) * i128::from(y.at.den))
                .cmp(&(i128::from(y.at.num) * i128::from(x.at.den)))
        });
        compare_lane(c, lane, &mid[lane], row)?;
    }
    Ok(())
}

// The beam graph, stems and rests are checked against their owners separately.
// Keep all other notes, ties, grace hosts, tuplets, directions and metadata.
fn stationary(s: &Score, xml: &str, keys_proved:bool) -> Outcome<Score> {
    let doc = Document::parse(xml).map_err(|why| bad(why.to_string()))?;
    let mut base = Score {
        bars: s.bars.clone(),
        events: s.events.clone(),
        shapes: s.shapes.clone(),
        links: s
            .links
            .iter()
            .filter(|l| !matches!(l.kind, LinkKind::Beam(_)))
            .cloned()
            .collect(),
        ..Score::default()
    };
    for (j, n) in doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .enumerate()
    {
        if base.events[j].heads.is_empty() {
            continue;
        }
        let mut sig = String::new();
        for child in n.children().filter(Node::is_element) {
            if !matches!(child.tag_name().name(), "beam" | "stem" | "pitch" | "voice") {
                sig.push_str(&xml[child.range()]);
            }
        }
        base.shapes[j] = sig;
    }
    filtered_skeleton(&base,keys_proved)
}
fn notation(docs: [&Snapshot<'_>; 3], scores: [&Score; 3],keys_proved:bool) -> Outcome<()> {
    let [o, m, p] = docs;

    let [a, b, c] = scores;
    let mut first = stationary(a, o.xml,keys_proved)?;
    let mut mid = stationary(b, m.xml,keys_proved)?;
    let out = stationary(c, p.xml,keys_proved)?;
    // Pitch and time were read independently from all three notes against
    // the same occurrence. Only the enharmonic spelling can differ.
    for pair in [(&mut first, &out), (&mut mid, &out)] {
        let (original, reference) = pair;
        let target = ordinals(reference);
        for (k, i) in ordinals(original) {
            let t = reference.event(*target.get(&k).ok_or_else(|| bad("missing printed key"))?);
            let e = &mut original.events[i as usize - 1];
            if let (
                EventKind::Head {
                    midi: x,
                    written: u,
                },
                EventKind::Head {
                    midi: y,
                    written: v,
                },
            ) = (&mut e.kind, &t.kind)
                && x == y
            {
                u.clone_from(v);
            }
        }
        original.check(reference)?;
    }
    Ok(())
}
pub fn printed_course(
    source: &[Source],
    warnings: &[String],
    docs: [&Snapshot<'_>; 3],
    proof: &[WrittenAdvance],
    installed: &[Extension],
    label: impl Fn(Id, &str) -> bool,
) -> Outcome<Printed> {
    require(!proof.is_empty(),"no adopted cursor")?;
    build_printed(source,warnings,docs,proof,installed,label,None)
}

#[derive(Clone,Copy)]
pub struct SectionKey {
    pub measure:usize,
    pub opening:i32,
    pub target:i32,
}

// No arbitrary additions or removals. Each surface must have a single
// staff-global opening key and the two writers must agree on one new key.
fn key_course(xml:&str, key:SectionKey, target:bool)->Outcome<()>{
    let doc=Document::parse(xml).map_err(|why|bad(why.to_string()))?;
    let mut found=Vec::new();
    let mut boundary=0;
    for (i,m) in doc.descendants().filter(|n|n.has_tag_name("measure")).enumerate(){
        let selected=m.attribute("number").and_then(|n|n.parse::<usize>().ok())==Some(key.measure);
        if selected{boundary+=1}
        let mut moved=false;
        for n in m.children().filter(Node::is_element){
            if matches!(n.tag_name().name(),"note"|"forward"|"backup"){moved=true}
            if !n.has_tag_name("attributes"){continue}
            for k in n.children().filter(|k|k.has_tag_name("key")){
                let leaves=k.children().filter(Node::is_element).collect::<Vec<_>>();
                require(!moved && k.attributes().len()==0 && leaves.len()==1
                    && leaves[0].has_tag_name("fifths") && leaves[0].attributes().len()==0
                    && (i==0 || selected),"unbound section key")?;
                found.push((i==0,selected,leaves[0].text().and_then(|s|s.trim().parse::<i32>().ok())));
            }
        }
    }
    let mut wanted=vec![(true,false,Some(key.opening))];
    if target {wanted.push((false,true,Some(key.target)))}
    require(boundary==1 && key.opening!=key.target && (-7..=7).contains(&key.target)
        && (-7..=7).contains(&key.opening) && found==wanted,"different key course")
}

pub fn section_course(
    source:&[Source],warnings:&[String],docs:[&Snapshot<'_>;3],
    installed:&[Extension],label:impl Fn(Id,&str)->bool,key:SectionKey,
)->Outcome<Printed>{
    for (i,s) in docs.iter().enumerate(){
        key_course(s.xml,key,i!=0)?;
        let doc=Document::parse(s.xml).map_err(|why|bad(why.to_string()))?;
        require(!doc.descendants().any(|n|n.has_tag_name("forward")),"unexpected section cursor")?;
    }
    build_printed(source,warnings,docs,&[],installed,label,Some(key))
}
fn build_printed(
    source:&[Source],warnings:&[String],docs:[&Snapshot<'_>;3],proof:&[WrittenAdvance],
    installed:&[Extension],label:impl Fn(Id,&str)->bool,section:Option<SectionKey>,
)->Outcome<Printed>{
    let [o, m, p] = docs;
    stem_course::print_ancestry(o, p)?;
    require(
        custody::document_labels(o.xml)? == custody::document_labels(m.xml)?
            && custody::bar_data(o.xml)? == custody::bar_data(m.xml)?,
        "source labels",
    )?;
    let empty=[Vec::new(),Vec::new()];
    let path=if section.is_some(){Passage::Paired(&empty)}else{Passage::Printed(proof)};
    let Course {
        scores: [a, b, c],
        graphs: [_, _, graph],
        ..
    } = replay(source, docs, path, installed, &label)?;
    for s in [&a, &b, &c] {
        let tr = s.transit.as_ref().ok_or_else(|| bad("missing course"))?;
        if let Some(why) = &tr.display {
            return Err(why.clone());
        }
    }
    silence(docs, [&a, &b, &c], proof)?;
    notation(docs, [&a, &b, &c],section.is_some())?;
    assemble(source,warnings,docs,c,graph)
}

// Two disjoint writers: labelled alignment from the master and
// neutral retirements from the print journal. Neither can sign for the other.
pub fn mixed_course(source:&[Source],warnings:&[String],docs:[&Snapshot<'_>;3],
    cuts:[&[WrittenAdvance];2],installed:&[Extension],label:impl Fn(Id,&str)->bool)->Outcome<Printed>{
    let [o,m,p]=docs;
    let [left,right]=cuts;
    stem_course::print_ancestry(o,p)?;
    require(custody::document_labels(o.xml)?==custody::document_labels(m.xml)?
        && custody::bar_data(o.xml)?==custody::bar_data(m.xml)?,"source labels")?;
    let Course{scores:[mut a,b,c],graphs:[_,_,graph],..}=replay(source,docs,Passage::Mixed(left,right),installed,&label)?;
    for s in [&a,&b,&c]{
        let tr=s.transit.as_ref().ok_or_else(||bad("missing mixed course"))?;
        if let Some(why)=&tr.display{return Err(why.clone())}
    }
    let middle=rests(&b,m.xml,left)?;
    bind_lanes(&mut a,&b,Some(&middle),true)?;
    let old=rests(&a,o.xml,&[])?;
    let mut new=rests(&c,p.xml,&[])?;
    let inherited=|x:&WrittenAdvance,y:&WrittenAdvance|
        (x.bar,x.staff,&x.voice,x.unit)==(y.bar,y.staff,&y.voice,y.unit)
        && y.at<=x.at && (x.end==y.end || (y.at<x.at && x.end<y.end));
    for x in left{
        require(right.iter().filter(|y|inherited(x,y)).count()==1,"missing inherited alignment")?;
    }
    for w in right{
        let start=c.bars.iter().find(|r|r.id==w.bar).ok_or_else(||bad("cursor bar"))?.start;
        let at=shifted(start,w.at,w.unit)?;
        let end=shifted(start,w.end,w.unit)?;
        let lane=(w.bar,w.staff,w.voice.clone());
        let mut tails=left.iter().filter(|x|inherited(x,w));
        let retire_end=if let Some(x)=tails.next(){
            require(tails.next().is_none(),"ambiguous inherited alignment")?;
            let split=shifted(start,x.at,x.unit)?;
            if earlier(at,split) {
                let one=|map:&Map<Lane,Vec<Span>>,stop:Time|map.get(&lane).is_some_and(|row|
                    row.iter().filter(|s|s.at==at && s.end==stop && written_rest(s)).count()==1);
                require(one(&old,end) && one(&middle,split),"missing written alignment prefix")?;
                let stop=shifted(start,x.end,x.unit)?;
                if earlier(stop,end) {
                    require(middle.get(&lane).is_some_and(|row|row.windows(3).filter(|r|
                        split_middle(r,at,end) && r[1].at==split && r[1].end==stop).count()==1),
                        "missing measured alignment suffix")?;
                    require(!occupied(&c,&lane,stop,end),"occupied print suffix")?;
                    cover(&c,&lane,stop,end)?;
                }
                require(covered(&c,w.bar,w.staff,split,stop),"uncovered inherited alignment")?;
            }
            split
        }else{end};
        if earlier(at,retire_end){
            require(!occupied(&c,&lane,at,retire_end),"occupied print retirement")?;
            cover(&c,&lane,at,retire_end)?;
        }
        new.entry(lane).or_default().push(Span{at,end,advance:true,value:String::new(),display:String::new()});
    }
    require(old.keys().eq(middle.keys()) && middle.keys().eq(new.keys()),"mixed lanes")?;
    for (lane,row) in &mut new{
        row.sort_by(|x,y|if earlier(x.at,y.at){std::cmp::Ordering::Less}
            else if earlier(y.at,x.at){std::cmp::Ordering::Greater}else{std::cmp::Ordering::Equal});
        let first=partition(&old[lane])?;
        require(first==partition(&middle[lane])? && first==partition(row)?,"mixed time partition")?;
    }
    // Voice changes have been checked against the live label owner by replay.
    let ids=ordinals(&b);
    for (key,id) in ordinals(&a){
        let e=b.event(*ids.get(&key).ok_or_else(||bad("missing mixed note"))?);
        a.events[id as usize-1].voice.clone_from(&e.voice);
    }
    notation(docs,[&a,&b,&c],false)?;
    assemble(source,warnings,docs,c,graph)
}

fn partition(spans:&[Span])->Outcome<Vec<(Time,Time)>>{
    let mut result:Vec<(Time,Time)>=Vec::new();
    for x in spans{
        require(earlier(x.at,x.end) && (x.advance || written_rest(x)),"invalid partition value")?;
        if let Some((_,end))=result.last_mut(){
            require(!earlier(x.at,*end),"overlapping partition")?;
            if *end==x.at{*end=x.end;continue}
        }
        result.push((x.at,x.end));
    }
    Ok(result)
}

fn assemble(source:&[Source],warnings:&[String],docs:[&Snapshot<'_>;3],mut c:Score,graph:Graph)->Outcome<Printed>{
    let [o,m,p]=docs;
    let (master, _) = m.index()?;
    let (target, _) = p.index()?;
    let bindings = master
        .into_iter()
        .map(|(id, notes)| Binding {
            source: id,
            master_notes: notes,
            print_notes: target[&id].clone(),
        })
        .collect();
    let input = Input {
        source: source.to_vec(),
        master_xml: m.xml.into(),
        print_xml: p.xml.into(),
        warnings: warnings.to_vec(),
        bindings,
    };
    let plan = Plan {
        shared_stems: Default::default(),
        source: input.source.clone(),
        bindings: input.bindings.clone(),
        measures: c.bars,
        events: c.events,
        links: c.links,
        warnings: input.warnings.clone(),
        master_xml: input.master_xml.clone(),
        print_xml: input.print_xml.clone(),
    };
    bar_styles(&plan)?;
    labels(&plan)?;
    bar_numbers(&plan)?;
    meter_proof(o.xml, &plan)?;
    meter_proof(m.xml, &plan)?;
    changes(&plan)?;
    let beams = graph
        .groups
        .into_iter()
        .map(|(level, keys)| BeamGroup {
            level,
            members: keys.iter().map(|k| k.0).collect(),
        })
        .collect::<Vec<_>>();
    let groups = beam_owners(&plan, &beams)?;
    let trace = c.transit.take().ok_or_else(|| bad("missing print chart"))?;
    Ok(Printed {
        input,
        plan,
        groups,
        beams,
        trace,
    })
}

// Direct route only. Read the actual committed file and retain its transit
// record. It cannot inherit a cursor from a non-existent render writer.
pub fn direct_printed(source:&[Source],warnings:&[String],docs:[&Snapshot<'_>;3],
    steps:&[WrittenAdvance],stems:Option<&stem_course::MasterPass<'_>>,label:impl Fn(Id,&str)->bool)->Outcome<Printed>{
    let [origin,master,file]=docs;
    let (input,plan,groups,_,beams)=super::super::project_direct(source,warnings,[origin,master,file],steps,stems,label)?;
    let (a,_)=origin.index()?;
    let (b,_)=file.index()?;
    let basis=Input{source:source.to_vec(), master_xml:origin.xml.to_owned(),print_xml:file.xml.to_owned(),
        warnings:warnings.to_vec(),bindings:a.iter().map(|(&id,notes)| Binding{source:id,master_notes:notes.clone(),
            print_notes:b[&id].clone()}).collect()};
    let first=bind_source(read::beam_course(origin.xml,Map::new(),&[],false)?,&basis,false)?;
    let edges=from_original(&first,&b)?;
    let score=bind_source(read::beam_course(file.xml,edges,steps,false)?,&input,true)?;
    let trace=score.transit.ok_or_else(||bad("direct course not read"))?;
    require(trace.display.is_none() && trace.used.is_empty() && score.events==plan.events,"direct occurrence drift")?;
    Ok(Printed{input,plan,groups,beams,trace})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_change_requires_its_exact_boundary_and_two_plain_signatures(){
        for measure in [7,41]{
            let key=SectionKey{measure,opening:0,target:3};
            let original=format!("<part><measure><attributes><key><fifths>0</fifths></key></attributes></measure><measure number='{measure}'><note/></measure></part>");
            let added="<attributes><key><fifths>3</fifths></key></attributes>";
            let written=original.replace("<note/>",&format!("{added}<note/>"));
            assert!(key_course(&original,key,false).is_ok());
            assert!(key_course(&written,key,true).is_ok());
            for wrong in [original.clone(),written.replace(">3<",">2<"),written.replace("<key>","<key number='2'>"),
                written.replace(added,&added.repeat(2)),written.replace(added,&format!("<note/>{added}"))]{
                assert!(key_course(&wrong,key,true).is_err());
            }
        }
    }

    fn time(n: i64) -> Time {
        Time { num: n, den: 1 }
    }
    fn span(start: i64, end: i64, advance: bool) -> Span {
        Span {
            at: time(start),
            end: time(end),
            advance,
            value: String::new(),
            display: String::new(),
        }
    }
    fn rest(staff: u8, voice: &str, start: i64, end: i64) -> Event {
        Event {
            id: 1,
            heads: vec![],
            bar: 1,
            staff,
            voice: voice.to_string(),
            at: time(start),
            end: time(end),
            kind: EventKind::Rest,
            print_note: None,
            visible: true,
            grace: None,
            chord: None,
        }
    }
    fn lane() -> Lane {
        (1, 1, "alto".into())
    }
    #[test]
    fn cursor_needs_continuous_visible_parallel_time() {
        let mut score = Score::default();
        for other in [
            rest(1, "tenor", 0, 1),
            rest(2, "tenor", 0, 2),
            rest(1, "alto", 0, 2),
        ] {
            score.events.push(other);
            assert!(cover(&score, &lane(), time(0), time(2)).is_err());
        }
        let mut hidden = rest(1, "tenor", 1, 2);
        hidden.visible = false;
        score.events.push(hidden);
        assert!(cover(&score, &lane(), time(0), time(2)).is_err());
        score.events.push(rest(1, "tenor", 1, 2));
        assert!(cover(&score, &lane(), time(0), time(2)).is_ok());
    }
    #[test]
    fn cursor_consumes_whole_adjacent_rests_never_a_fraction() {
        let mut score = Score::default();
        score.events.push(rest(1, "tenor", 0, 3));
        let pair = [span(0, 1, false), span(1, 3, false)];
        assert!(compare_lane(&score, &lane(), &pair, &[span(0, 3, false)]).is_ok());
        assert!(compare_lane(&score, &lane(), &pair, &[span(0, 3, true)]).is_ok());
        // Ein Teil einer Pause oder eine Lücke dazwischen bleibt unbelegt.
        assert!(compare_lane(&score, &lane(), &pair, &[span(0, 2, true)]).is_err());
        let gap = [span(0, 1, false), span(2, 3, false)];
        assert!(compare_lane(&score, &lane(), &gap, &[span(0, 3, true)]).is_err());
        assert!(
            compare_lane(
                &score,
                &lane(),
                &pair,
                &[span(0, 1, true), span(1, 3, false)]
            )
            .is_ok()
        );
        assert!(
            compare_lane(
                &score,
                &lane(),
                &pair,
                &[span(0, 1, true), span(1, 2, true)]
            )
            .is_err()
        );
        assert!(compare_lane(&score, &lane(), &pair, &[span(0, 1, true)]).is_err());
    }
    #[test]
    fn no_union_across_a_gap_or_sounding_head() {
        let mut score = Score::default();
        let wanted = [span(0, 3, false)];
        assert!(
            compare_lane(
                &score,
                &lane(),
                &[span(0, 1, false), span(2, 3, false)],
                &wanted
            )
            .is_err()
        );
        let mut head = rest(1, "alto", 1, 2);
        head.heads.push(3);
        head.kind = EventKind::Head {
            midi: 60,
            written: "C4".into(),
        };
        score.events.push(head);
        assert!(
            compare_lane(
                &score,
                &lane(),
                &[span(0, 1, false), span(1, 3, false)],
                &wanted
            )
            .is_err()
        );
    }

    #[test]
    fn exact_regrouping_in_both_directions_preserves_gaps_and_cursor_boundaries() {
        let s = Score::default();
        for offset in [0, 17] {
            let at = |x: i64, y: i64| span(offset + x, offset + y, false);
            let one = [at(0, 4)];
            let split = [at(0, 1), at(1, 4)];
            let other = [at(0, 2), at(2, 3), at(3, 4)];
            for (a, b) in [
                (&one[..], &split[..]),
                (&split[..], &other[..]),
                (&other[..], &one[..]),
            ] {
                assert!(compare_lane(&s, &lane(), a, b).is_ok());
            }
            for bad in [
                [at(0, 2), at(1, 4)],
                [at(0, 1), at(2, 4)],
                [at(0, 1), at(1, 5)],
                [at(0, 1), at(1, 1)],
            ] {
                assert!(compare_lane(&s, &lane(), &one, &bad).is_err());
                assert!(compare_lane(&s, &lane(), &bad, &one).is_err());
            }
            let mut mixed = split;
            mixed[1].advance = true;
            assert!(compare_lane(&s, &lane(), &one, &mixed).is_err());
        }
    }
    #[test]
    fn parallel_support_cannot_excuse_own_occupied_time() {
        let mut s = Score::default();
        s.events.push(rest(1, "tenor", 0, 3));
        s.events.push(rest(1, "alto", 1, 2));
        assert!(compare_lane(&s, &lane(), &[span(0, 3, false)], &[span(0, 3, true)]).is_err());
    }
}

