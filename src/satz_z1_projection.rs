//! Read the same independently identified attacks through the three writers.
//! A successful projection supplies a candidate only. No print permission.
use super::*;
#[path="satz_z1_time_proof.rs"]
mod time_proof;
#[path="satz_z1_voice_window.rs"]
mod voice_window;
#[path="satz_z1_beam_course.rs"]
pub mod course;
pub use time_proof::{TimeProof,master_clock,timed_pair,timed_print,printed_groups};
type Index = Map<Id,Vec<usize>>;
type Sequence = Map<(Id, usize), Id>;
pub type Output = (Input, Plan, Map<Id,Vec<Id>>, [usize;4], Vec<BeamGroup>);
fn ordinals(score:&Score) -> Sequence {
    let mut ids = Map::new();
    let mut counts = Map::new();
    for e in &score.events {
        if let [s]=e.heads.as_slice() {
            let slot=counts.entry(*s).or_insert(0);
            ids.insert((*s,*slot),e.id);
            *slot+=1;
        }
    }
    ids
}
pub(super) fn from_original(s:&Score, target:&Index) -> Outcome<groups::Edges> {
    let keys=ordinals(s).into_iter().map(|(k,id)|(id,k)).collect::<Map<_,_>>();
    let mut out=groups::Edges::new();
    for l in &s.links {
        let LinkKind::Beam(level)=l.kind else{continue};
        let ids = l.events.iter().map(|id|{
            let (src,part)=keys.get(id).ok_or_else(||bad("beam receipt"))?;
            target.get(src).and_then(|v|v.get(*part)).map(|&j|j as Id+1).ok_or_else(|| bad("missing beam head"))
        }).collect::<Outcome<Vec<_>>>()?;
        require(ids.len()>=2&&ids.windows(2).all(|p|p[0]<p[1]),"beam order")?;
        for (pos,id) in ids.iter().enumerate(){
            let row = if pos==0 { ("begin",vec![]) } else if pos+1==ids.len() {("end",ids.clone())} else {("continue",vec![])};
            require(out.insert((*id,level),row).is_none(),"repeated edge")?;
        }
    }
    Ok(out)
}
pub fn project(source:&[Source], warnings:&[String],origin:&Snapshot<'_>,master:&Snapshot<'_>,print:&Snapshot<'_>,proof:&[Vec<WrittenAdvance>;2],label:impl Fn(Id,&str)->bool)->Outcome<Output>{
    project_mode(source,warnings,[origin,master,print],proof,label,false,false)
}

fn project_direct(source:&[Source],warnings:&[String],docs:[&Snapshot<'_>;3],steps:&[WrittenAdvance],
    stems:Option<&stem_course::MasterPass<'_>>,label:impl Fn(Id,&str)->bool)->Outcome<Output>{
    let [origin,master,print]=docs;
    require(master.xml.as_bytes()==print.xml.as_bytes(),"different direct readback")?;
    if let Some(pass)=stems{pass.direct(origin,master)?;}
    course::direct_master_source(source,origin,master,print.xml.as_bytes(),steps,&label,stems)?;
    project_mode(source,warnings,docs,&[steps.to_vec(),steps.to_vec()],label,true,stems.is_some())
}

fn project_mode(source:&[Source],warnings:&[String],docs:[&Snapshot<'_>;3],
    proof:&[Vec<WrittenAdvance>;2],label:impl Fn(Id,&str)->bool,direct:bool,stems:bool)->Outcome<Output>{
    let [origin,master,print]=docs;
    // Absence is established from all three live documents. An empty
    // receipt list alone cannot certify a missing writer or an omitted cursor.
    if proof[0].is_empty() {
        for xml in [origin.xml, master.xml, print.xml] {
            let doc=Document::parse(xml).map_err(|why|bad(why.to_string()))?;
            require(!doc.descendants().any(|n|n.is_element()&&n.tag_name().name()=="forward"),"unpaired advances")?;
        }
    }
    require(proof[0].len()==proof[1].len()
        && proof[0].iter().zip(&proof[1]).all(|(m,p)|(m.bar,m.at,m.end,m.unit,m.staff,&m.voice)==(p.bar,p.at,p.end,p.unit,p.staff,&p.voice)),
        "unpaired advances")?;
    require(custody::document_labels(origin.xml)?==custody::document_labels(master.xml)?
        && custody::bar_data(origin.xml)?==custody::bar_data(master.xml)?,"source labels")?;
    let rows=parts(master);
    require(parts(origin)==rows && rows==parts(print),"changed occurrence order")?;
    let (a,orig)=origin.index()?;
    let (b,m)=master.index()?;
    let (c,p)=print.index()?;
    require(orig==m && m==p,"origin/attack/fragment changed")?;
    let pair=|left:&Index,right:&Index,l:&str,r:&str| Input{
        source:source.to_vec(), master_xml:l.to_owned(),print_xml:r.to_owned(),warnings:warnings.to_vec(),
        bindings:left.iter().map(|(&id,notes)| Binding{source:id,master_notes:notes.clone(),
            print_notes:right[&id].clone()}).collect(),
    };
    let input=pair(&b,&c,master.xml,print.xml);
    let source_pair=pair(&a,&b,origin.xml,master.xml);
    let mut initial=if direct {
        bind_source(read::direct_scene(origin.xml,groups::edges(&source_pair,false,&[])?,&[])?,&source_pair,false)?
    }else{read_bound(origin.xml,&source_pair,false,&[])?};
    let next=|xml:&str,right:bool,idx:&Index,w:&[WrittenAdvance]|{
       let edges=from_original(&initial,idx)?;
       let score=if direct{read::direct_scene(xml,edges,w)?}else{read::read_advances(xml,edges,w)?};
       bind_source(score,&input,right)
    };
    let mid=next(master.xml,false,&b,&proof[0])?;
    let out=next(print.xml,true,&c,&proof[1])?;
    time_proof::check(&initial,&mid)?;
    time_proof::check(&initial,&out)?;
    let mut counts=[0;4];
    if direct && stems{
        let targets=ordinals(&mid);
        for (key,from) in ordinals(&initial){
            let to=*targets.get(&key).ok_or_else(||bad("unmatched stem"))?;
            let old=&mut initial.shapes[from as usize-1];
            let new=&mid.shapes[to as usize-1];
            if old!=new{
                let flip=|s:&str|s.replace("<stem>up</stem>","<stem>down</stem>");
                require(flip(old)==flip(new),"change outside bound stem")?;
                old.clone_from(new);
            }
        }
    }
    compare_notes(&initial,&mid,&out,&label,&mut counts)?;
    if direct {
        let written=rests(&mid,master.xml,&proof[0])?;
        bind_lanes(&mut initial,&mid,Some(&written),false)?;
    }else if proof[0].is_empty() {
        bind_rests(&mut initial,&mid,&rests(&mid,master.xml,&[])?)?;
    }
    let written=rests(&mid,master.xml,&proof[0])?;
    compare_rests(&initial,&mid,&rests(&initial,origin.xml,&[])?,&written,false,&mut counts)?;
    compare_rests(&mid,&out,&written,&rests(&out,print.xml,&proof[1])?,true,&mut counts)?;
    let mut plan=Plan{shared_stems:Default::default(),source:input.source.clone(),bindings:input.bindings.clone(),measures:out.bars,
        events:out.events,links:out.links,warnings:input.warnings.clone(),master_xml:input.master_xml.clone(),print_xml:input.print_xml.clone()};
    if direct{
        for event in dotted_hooks(&plan)?{
            let id=plan.links.iter().map(|link|link.id).max().unwrap_or_default().checked_add(1).ok_or_else(overflow)?;
            plan.links.push(Link{id,kind:LinkKind::Other("hook:2:backward".into()),events:vec![event]});
        }
    }
    bar_styles(&plan)?;
    labels(&plan)?;
    bar_numbers(&plan)?;
    meter_proof(origin.xml,&plan)?;
    meter_proof(master.xml,&plan)?;
    changes(&plan)?;
    let original=initial.links.iter().filter_map(|l|match l.kind{
        LinkKind::Beam(level)=>Some(BeamGroup{level,members:l.events.iter().map(|&id|initial.event(id).heads[0]).collect()}),
        _=>None,
    }).collect::<Vec<_>>();
    let beams=beam_owners(&plan,&original)?;
    Ok((input,plan,beams,counts,original))
}
fn parts(s:&Snapshot<'_>)->Map<Id,Vec<(Id,Id,usize)>>{
    let mut keys=s.heads.iter().collect::<Vec<_>>();
    keys.sort_by_key(|r|r.bytes.start);
    let mut out=Map::<_,Vec<_>>::new();
    for r in keys {out.entry(r.source).or_default().push((r.attack,r.fragment,r.part));}
    out
}
fn shifted(t:Time,offset:i64,unit:i64)->Outcome<Time>{
    let d=u64::try_from(unit).map_err(|_|overflow())?;
    let n=(i128::from(t.num)*i128::from(d))
        .checked_add(i128::from(offset)*i128::from(t.den)).ok_or_else(overflow)?;
    Time::new(n.try_into().map_err(|_|overflow())?,t.den.checked_mul(d).ok_or_else(overflow)?)
}
type Lane=(Id,u8,String);
#[derive(Debug,PartialEq,Eq)]
struct Span {at:Time,end:Time,advance:bool,value:String,display:String}
fn rests(s:&Score,xml:&str,adv:&[WrittenAdvance])->Outcome<Map<Lane,Vec<Span>>>{
    let doc=Document::parse(xml).map_err(|e|bad(e.to_string()))?;
    let notes=doc.descendants().filter(|n|n.has_tag_name("note")).collect::<Vec<_>>();
    let mut out=Map::<_,Vec<_>>::new();
    for e in s.events.iter().filter(|e|e.kind==EventKind::Rest) {
        require(e.visible&&e.grace.is_none()&&e.chord.is_none()&&e.heads.is_empty(),"complex rest")?;
        let n=*notes.get((e.id as usize).checked_sub(1).ok_or_else(overflow)?).ok_or_else(||bad("missing rest ordinal"))?;
        fields(n,"rest duration voice staff type dot")?;
        let r=one(n,"rest")?.ok_or_else(||bad("rest"))?;
        require(r.attributes().all(|a|a.name()=="measure") && n.attributes().len()==0,"rest attributes")?;
        let whole = match r.attribute("measure") {
            Some("yes") => {
                let bar=s.bars.iter().find(|m|m.id==e.bar).ok_or_else(||bad("missing rest measure"))?;
                require((e.at,e.end)==(bar.start,bar.end),"partial measure rest")?;
                true
            }
            None | Some("no") => false,
            _ => return Err(bad("rest measure flag")),
        };
        let mut value=n.children().filter(|x|x.has_tag_name("type")||x.has_tag_name("dot"))
            .map(|x|&xml[x.range()]).collect::<String>();
        if whole {value.push_str("#measure");}
        out.entry((e.bar,e.staff,e.voice.clone())).or_default().push(Span{
            at:e.at,end:e.end,advance:false,value,display:r.children().filter(Node::is_element).map(|c|&xml[c.range()]).collect()});
    }
    for w in adv {
        let start=s.bars.iter().find(|x|x.id==w.bar).ok_or_else(||bad("advance bar"))?.start;
        let at=shifted(start,w.at,w.unit)?;
        let end=shifted(start,w.end,w.unit)?;
        require(w.unit>0 && w.at>=0 && w.at<w.end && !w.voice.is_empty()
            && s.bars.iter().any(|b|b.id==w.bar && !before(b.end,end)),"invalid movement")?;
        // A paired forward is an alignment. A backup may put sounding
        // heads with the same serialized label on its span. The live pair
        // and complete head coverage are both required. A print-only
        // retirement, by contrast, must be free in its own lane.
        require(covered(s,w.bar,w.staff,at,end), "uncovered movement")?;
        out.entry((w.bar,w.staff,w.voice.clone())).or_default().push(Span{
            at,end,advance:true,
            value:String::new(),display:String::new()});
    }
    let cmp=|a:Time,b:Time|(i128::from(a.num)*i128::from(b.den)).cmp(&(i128::from(b.num)*i128::from(a.den)));
    for row in out.values_mut(){
        row.sort_by(|x,y|cmp(x.at,y.at));
        require(row.windows(2).all(|p|!cmp(p[0].end,p[1].at).is_gt()),"overlapping rests")?;
    }
    Ok(out)
}
// A rest has no source id. Only a whole, one-to-one relabelling of
// the local lanes can transport it. The comparison below still proves
// its exact spelling, interval and display. Apply cycles simultaneously.
// A real alignment may replace the beginning of a rest, leaving several
// visible values. It cannot transfer a different interval or a sounding head.
fn written_rest(span:&Span)->bool{
    if span.advance || span.value.ends_with("#measure"){return false}
    let mut raw=span.value.as_str();
    let mut dots=0;
    while let Some(t)=raw.strip_suffix("<dot/>"){
        dots+=1;
        if dots>3{return false}
        raw=t;
    }
    let base=match raw{
        "<type>whole</type>"=>256, "<type>half</type>"=>128,
        "<type>quarter</type>"=>64, "<type>eighth</type>"=>32,
        "<type>16th</type>"=>16, "<type>32nd</type>"=>8,
        "<type>64th</type>"=>4, "<type>128th</type>"=>2,
        "<type>256th</type>"=>1, _=>return false,
    };
    shifted(span.at,base*((2<<dots)-1),64<<dots)==Ok(span.end)
}

// A measured value may precede the alignment. Both pieces have to
// occupy this exact rest in the same lane. No extra cut may intervene.
fn split_tail(row:&[Span],at:Time,end:Time)->bool{
    let [rest,cut,..]=row else{return false};
    rest.at==at && written_rest(rest) && rest.end==cut.at && cut.advance
        && before(cut.at,cut.end) && cut.end==end
}

// A rest cut strictly inside its written value needs two independent
// visible remainders. The mixed reader also verifies the writer history.
fn split_middle(row:&[Span],at:Time,end:Time)->bool{
    let [first,cut,last,..]=row else{return false};
    first.at==at && written_rest(first) && first.end==cut.at && cut.advance
        && before(cut.at,cut.end) && cut.end==last.at && written_rest(last) && last.end==end
}

fn split_prefix(row:&[Span],at:Time,end:Time)->Option<usize>{
    let (first,tail)=row.split_first()?;
    if !first.advance || first.at!=at || !before(at,first.end) || !before(first.end,end){return None}
    let mut cursor=first.end;
    for (i,piece) in tail.iter().enumerate(){
        if piece.at!=cursor || !written_rest(piece) || before(end,piece.end){return None}
        cursor=piece.end;
        if cursor==end{return Some(i+2)}
    }
    None
}

fn bind_silent_members(a:&mut Score,b:&Score)->Outcome<()>{
    bind_lanes(a,b,None,false)
}
// Heads of one lane may continue in two lanes. No relabelling can then carry
// its rests, but a rest that kept its lane and interval needs none. The caller
// still compares the whole silence of both surfaces, spelling included.
fn bind_rests(a:&mut Score,b:&Score,written:&Map<Lane,Vec<Span>>)->Outcome<()>{
    bind_silent_members(a,b).or_else(|why|bind_lanes(a,b,Some(written),false).map_err(|_|why))
}
fn bind_lanes(a:&mut Score,b:&Score,stationary:Option<&Map<Lane,Vec<Span>>>,mixed:bool)->Outcome<()>{
    let positions=ordinals(b);
    let mut outgoing=Map::<Lane,Set<String>>::new();
    let mut incoming=Map::<Lane,Set<String>>::new();
    let mut paired=Map::<(Id,u8),Vec<(Id,Id)>>::new();
    for (key,id) in ordinals(a) {
        let e=a.event(id);
        let f=b.event(*positions.get(&key).ok_or_else(||bad("missing lane anchor"))?);
        require((e.bar,e.staff,e.at,e.end)==(f.bar,f.staff,f.at,f.end),"lane anchor moved")?;
        paired.entry((e.bar,e.staff)).or_default().push((id,f.id));
        outgoing.entry((e.bar,e.staff,e.voice.clone())).or_default().insert(f.voice.clone());
        incoming.entry((e.bar,e.staff,f.voice.clone())).or_default().insert(e.voice.clone());
    }
    let mut changes=Vec::new();
    for (idx,e) in a.events.iter().enumerate().filter(|(_,e)|e.kind==EventKind::Rest) {
        let lane=(e.bar,e.staff,e.voice.clone());
        // An unchanged silent interval does not move with an adjacent
        // attack. A checked master cut may occupy exactly that same slot.
        // compare_rests still verifies the complete partition afterwards.
        if stationary.and_then(|m|m.get(&lane)).is_some_and(|row|row.iter().enumerate().any(|(i,r)|r.at==e.at && (r.end==e.end
            || (mixed && (split_tail(&row[i..],e.at,e.end) || split_middle(&row[i..],e.at,e.end))) || split_prefix(&row[i..],e.at,e.end).is_some()))){
            continue
        }
        let Some(targets)=outgoing.get(&lane) else {
            // A silent-only lane must stay in place and cannot acquire
            // another lane's anchors.
            require(!incoming.contains_key(&lane),"occupied silent lane")?;
            continue;
        };
        require(targets.len()==1,"divided voice")?;
        let to=targets.first().ok_or_else(||bad("unbound rest voice"))?;
        let dest=(e.bar,e.staff,to.clone());
        if incoming.get(&dest).is_some_and(|s|s.len()==2 && s.contains(to) && s.contains(&e.voice))
            && voice_window::stationary_rest(a,b,&paired[&(e.bar,e.staff)],e,to) {
            continue;
        }
        require(incoming.get(&dest).is_some_and(|sources|sources.len()==1
            && sources.contains(&e.voice)), "merged voice")?;
        if *to!=e.voice {
            // Follow every displaced label to a free slot or to its start.
            let mut cursor=dest;
            let mut seen=Set::new();
            while cursor!=lane {
                require(seen.insert(cursor.clone()),"foreign voice cycle")?;
                let Some(next)=outgoing.get(&cursor) else {
                    require(!a.events.iter().any(|x| (x.bar,x.staff,&x.voice)==(cursor.0,cursor.1,&cursor.2)
                        && x.kind==EventKind::Rest),"occupied lane")?;
                    break;
                };
                require(next.len()==1,"divided target voice")?;
                cursor.2=next.first().ok_or_else(||bad("missing target"))?.clone();
                require(incoming.get(&cursor).is_some_and(|v|v.len()==1),"merged target voice")?;
            }
            changes.push((idx,to.clone()));
        }
    }
    for (i,voice) in changes {a.events[i].voice=voice;}
    Ok(())
}

fn compare_rests(a:&Score,b:&Score,x:&Map<Lane,Vec<Span>>,y:&Map<Lane,Vec<Span>>,publication:bool,counts:&mut [usize;4])->Outcome<()>{
    require(x.keys().eq(y.keys()),"different silence lanes")?;
    for (key,row) in x {
        let next=&y[key];
        if row==next{continue}
        let (bar,st,_)=key;
        let m=a.bars.iter().find(|m|m.id==*bar).ok_or_else(||bad("missing measure"))?;
        if publication && row.len()>1 && next.len()==1 {
            require(!row.iter().any(|e|e.advance)&&!next[0].advance
                && row[0].at==m.start && row[row.len()-1].end==m.end
                && next[0].at==m.start && next[0].end==m.end
                && row.windows(2).all(|p|p[0].end==p[1].at)
                && !a.events.iter().chain(&b.events).any(|e|e.bar==*bar&&e.staff==*st&&!e.heads.is_empty())
                && x.keys().filter(|(i,j,_)|i==bar&&j==st).count()==1,"non-silent consolidation")?;
            counts[3]+=1;
            continue;
        }
        let mut spans=next.iter();
        for old in row {
            if !publication && let Some(n)=split_prefix(spans.as_slice(),old.at,old.end) {
                require(written_rest(old),"unverified rest before alignment")?;
                let cut=spans.as_slice()[0].end;
                let sounding=|s:&Score,at:Time|s.events.iter().any(|e|
                    (e.bar,e.staff,&e.voice)==(key.0,key.1,&key.2) && !e.heads.is_empty()
                    && before(e.at,e.end) && before(e.at,old.end) && before(at,e.end));
                require(!sounding(a,old.at) && !sounding(b,cut),
                    "occupied remainder after alignment")?;
                spans.nth(n-1);
                continue;
            }
            let item=spans.next().ok_or_else(||bad("missing silence"))?;
            require(item.at==old.at,"shifted silence")?;
            if publication {
                require(item.end==old.end&&item.advance==old.advance&&item.value==old.value,"changed rest")?;
                counts[2]+=usize::from(item.display!=old.display);
            } else if item.end==old.end {
                require(item.advance || item==old,"unproved silence")?;
            } else {
                let tail=spans.next().ok_or_else(||bad("missing advance"))?;
                require(!item.advance&&tail.advance&&item.end==tail.at&&tail.end==old.end,"unproved partition")?;
            }
        }
        require(spans.next().is_none(),"extra silence")?;
    }
    Ok(())
}
// Use the ordinary bijective event and link check on the remaining events.
// No anonymous endpoint can be transported by a proved change of rest value.
fn skeleton(s:&Score)->Outcome<Score>{ filtered_skeleton(s,false) }
fn filtered_skeleton(s:&Score,keys_proved:bool)->Outcome<Score>{
    // Keep every visible rest carrying a beam edge. Transform the complete
    // level/head/rest/head relation with the same bijection as the links.
    let retained=s.beam_rests.iter().map(|entry|entry.2).collect::<Set<_>>();
    let mut t=Score{bars:s.bars.clone(),..Score::default()};
    let mut ids=Map::new();
    for e in &s.events{
        if e.kind==EventKind::Rest && !retained.contains(&e.id){continue}
        if keys_proved && matches!(e.kind,EventKind::Key(_)){continue}
        ids.insert(e.id,t.events.len() as Id+1);
        t.events.push(e.clone());
        t.shapes.push(s.shapes[e.id as usize-1].clone());
    }
    let map=|id:Id|ids.get(&id).copied().ok_or_else(||bad("unbound endpoint"));
    for e in &mut t.events{
        e.id=map(e.id)?;
        e.chord=e.chord.map(map).transpose()?;
        if let Some((target,rank))=e.grace { e.grace=Some((map(target)?,rank)); }
    }
    for l in &s.links{t.connect(l.kind.clone(),l.events.iter().copied().map(map).collect::<Outcome<_>>()?);}
    for &(level,left,rest,right) in &s.beam_rests{
        t.beam_rests.push((level,map(left)?,map(rest)?,map(right)?));
    }
    Ok(t)
}
fn compare_notes(initial:&Score,mid:&Score,out:&Score,label:&impl Fn(Id,&str)->bool,counts:&mut [usize;4])->Outcome<()>{
    let mut a=skeleton(initial)?;
    let b=skeleton(mid)?;
    let c=skeleton(out)?;
    let seq=ordinals(&b);
    let mut seen=Map::new();
    for e in &mut a.events{
        if let [source]=e.heads.as_slice(){
            let slot=seen.entry(*source).or_insert(0);
            let id=seq.get(&(*source,*slot)).ok_or_else(||bad("missing occurrence"))?;
            *slot+=1;
            let f=b.event(*id);
            if e.voice!=f.voice {
                require(label(*source,&f.voice),"unproved voice projection")?;
                e.voice.clone_from(&f.voice);
                counts[0]+=1;
            }
            // Both written forms have been independently read back against
            // this same source MIDI key. Do not normalize the print writer.
            if let (EventKind::Head{midi:x,written:u},EventKind::Head{midi:y,written:v})=(&mut e.kind,&f.kind)
                && *x==*y && u!=v {
                u.clone_from(v);
                counts[1]+=1;
            }
        }
    }
    a.check(&b)?;
    b.check(&c)
}

pub(super) fn before(a:Time,b:Time)->bool{
    i128::from(a.num)*i128::from(b.den)<i128::from(b.num)*i128::from(a.den)
}
fn occupied(score:&Score,key:&Lane,start:Time,end:Time)->bool{
    score.events.iter().any(|e| (e.bar,e.staff,&e.voice)==(key.0,key.1,&key.2)
        && before(e.at,e.end) && before(e.at,end) && before(start,e.end))
}
fn covered(score:&Score,bar:Id,staff:u8,start:Time,end:Time)->bool{
    let less=|a:Time,b:Time|i128::from(a.num)*i128::from(b.den)<i128::from(b.num)*i128::from(a.den);
    if !less(start,end){return false}
    let mut through=start;
    while less(through,end) {
        let Some(next)=score.events.iter().filter(|e|e.bar==bar && e.staff==staff && e.visible
            && !e.heads.is_empty() && !less(through,e.at) && less(through,e.end))
            .map(|e|e.end).reduce(|a,b|if less(a,b){b}else{a}) else{return false};
        through=next;
    }
    true
}
// An isolated sixteenth after a dotted eighth closes that quarter.
// This is an engraving decision, never a new input beam group.
pub(crate) fn dotted_hooks(plan:&Plan)->Outcome<Set<Id>>{
    if !plan.links.iter().any(|g|g.kind==LinkKind::Beam(1) && g.events.len()==3){return Ok(Set::new())}
    let doc=Document::parse(&plan.print_xml).map_err(|why|bad(why.to_string()))?;
    let notes=doc.descendants().filter(|n|n.has_tag_name("note")).collect::<Vec<_>>();
    let events=plan.events.iter().map(|e|(e.id,e)).collect::<Map<_,_>>();
    let mut result=Set::new();
    let value=|id:Id,expected:&str,dots:usize,edge:&str|->bool{
        let Some(n)=events.get(&id).and_then(|e|e.print_note).and_then(|i|notes.get(i)).copied() else{return false};
        let beams=n.children().filter(|q|q.has_tag_name("beam")).collect::<Vec<_>>();
        n.children().any(|q|q.has_tag_name("type") && q.text()==Some(expected))
            && n.children().filter(|q|q.has_tag_name("dot")).count()==dots
            && !n.children().any(|q|q.has_tag_name("time-modification"))
            && matches!(beams.as_slice(),[q] if q.attribute("number").unwrap_or("1")=="1" && q.text()==Some(edge))
    };
    let length=|e:&Event,n:i128|{
        let (a,b)=(e.at,e.end);
        if a.den==0 || b.den==0{return false}
        let actual=(i128::from(b.num)*i128::from(a.den)).checked_sub(i128::from(a.num)*i128::from(b.den)).and_then(|v|v.checked_mul(4));
        actual.is_some() && actual==n.checked_mul(i128::from(a.den)).and_then(|v|v.checked_mul(i128::from(b.den)))
    };
    for g in &plan.links{
        if g.kind!=LinkKind::Beam(1){continue}
        let [a,b,c]=g.events.as_slice() else{continue};
        if !value(*a,"eighth",1,"begin") || !value(*b,"16th",0,"continue") || !value(*c,"eighth",0,"end"){continue}
        let Some((&x,&y,&z))=events.get(a).zip(events.get(b)).zip(events.get(c)).map(|((x,y),z)|(x,y,z)) else{return Err(bad("hook anchor"))};
        if [x,y,z].iter().all(|e|e.visible && e.grace.is_none() && e.chord.is_none()
            && matches!(e.kind,EventKind::Head{..}) && (e.bar,e.staff)==(x.bar,x.staff))
            && x.voice==y.voice && x.end==y.at && y.end==z.at && length(x,3) && length(y,1) && length(z,2){
            require(result.insert(*b),"multiple hook parents")?;
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    // One rest, then two heads. `second` is the lane of the last head.
    fn opened(second:&str)->Score{
        let events=[("A",None),("A",Some(1)),(second,Some(2))].into_iter().zip(0i64..).map(|((voice,source),at)|Event{
            id:at as Id+1,bar:1,at:Time::new(at,1).unwrap(),end:Time::new(at+1,1).unwrap(),staff:1,
            voice:voice.into(),chord:None,grace:None,visible:true,print_note:Some(at as usize),
            heads:source.into_iter().collect(),
            kind:source.map_or(EventKind::Rest,|_|EventKind::Head{midi:60,written:"C4".into()}),
        }).collect();
        Score{events,..Score::default()}
    }
    #[test]
    fn a_rest_that_stays_needs_no_owner_when_its_lane_divides(){
        let row=|end:i64|Map::from([((1,1,"A".to_owned()),vec![Span{at:Time::new(0,1).unwrap(),
            end:Time::new(end,1).unwrap(),advance:false,value:String::new(),display:String::new()}])]);
        let (mut a,b)=(opened("A"),opened("B"));
        bind_rests(&mut a,&b,&row(1)).unwrap();
        assert_eq!(a.events[0].voice,"A");
        // A shorter, foreign or missing rest stays unresolved for its original reason.
        let mut foreign=row(1);
        let moved=foreign.remove(&(1,1,"A".to_owned())).unwrap();
        foreign.insert((1,1,"B".to_owned()),moved);
        for written in [row(2),foreign,Map::new()]{
            let why=bind_rests(&mut opened("A"),&b,&written).unwrap_err();
            assert!(format!("{why:?}").contains("divided voice"),"{why:?}");
        }
        // A whole lane is still relabelled as before.
        let mut whole=opened("A");
        let mut target=opened("B");
        target.events[1].voice="B".into();
        bind_rests(&mut whole,&target,&row(1)).unwrap();
        assert_eq!(whole.events[0].voice,"B");
    }
    #[test]
    fn short_hook_needs_one_exact_dotted_group(){
        let mut plan=crate::z1::plan(&crate::beispiel::input()).unwrap();
        plan.links=vec![Link{id:1,kind:LinkKind::Beam(1),events:vec![1,2,3]}];
        plan.print_xml="<measure><note><type>eighth</type><dot/><beam>begin</beam></note><note><type>16th</type><beam>continue</beam></note><note><type>eighth</type><beam>end</beam></note></measure>".into();
        for (i,(a,b)) in [(0,3),(3,4),(4,6)].into_iter().enumerate(){
            plan.events[i].at=Time::new(a,4).unwrap();
            plan.events[i].end=Time::new(b,4).unwrap();
        }
        assert_eq!(dotted_hooks(&plan).unwrap(),Set::from([2]));
        let mut moved=plan.clone();
        moved.events[1].id=42; moved.links[0].events[1]=42;
        assert_eq!(dotted_hooks(&moved).unwrap(),Set::from([42]));
        plan.events[1].at=Time::new(1,2).unwrap();
        assert!(dotted_hooks(&plan).unwrap().is_empty());
        plan.events[1].at=Time::new(3,4).unwrap();
        plan.events[2].voice="later".into();
        assert_eq!(dotted_hooks(&plan).unwrap(),Set::from([2]));
        plan.events[1].voice="other".into();
        assert!(dotted_hooks(&plan).unwrap().is_empty());
        plan.events[1].voice=plan.events[0].voice.clone();
        plan.print_xml=plan.print_xml.replace("continue</beam>","continue</beam><beam number=\"2\">backward hook</beam>");
        assert!(dotted_hooks(&plan).unwrap().is_empty());
    }
    fn trial(offset:u16, mutation:usize)->Outcome<Output>{
        let input=crate::beispiel::shifted_input(offset);
        let snap=|xml:&str|{
            let doc=Document::parse(xml).expect("fixture");
            let mut heads=Vec::new();
            for (note,(source,part)) in doc.descendants().filter(|n|n.has_tag_name("note")
                && n.children().any(|c|c.has_tag_name("pitch"))).zip([(101,0),(102,0),(103,0),(104,0),(103,1),(105,0)]) {
                heads.push(HeadReceipt{source,attack:source,fragment:source,part,bytes:note.range()});
            }
            heads
        };
        if mutation>=10 {
            let from="<voice>2</voice>";
            let to="<voice>4</voice>";
            let left=input.master_xml.clone();
            let right=left.replacen(from,to,2);
            let mut out=right.clone();
            let mut mid=right.clone();
            let mut original=left;
            let extra="<forward><duration>2</duration></forward></measure>";
            match mutation {
                11=>mid=mid.replacen(to,from,1),
                12=>out=out.replacen(to,from,1),
                13=>original=original.replacen("</measure>",extra,1),
                14=>mid=mid.replacen("</measure>",extra,1),
                15=>out=out.replacen("</measure>",extra,1),
                16=>out=out.replacen("<rest/>","<rest/><dot/>",1),
                _=>()
            }
            return project(&input.source,&[],
                &Snapshot{xml:&original,heads:snap(&original)},
                &Snapshot{xml:&mid,heads:snap(&mid)},
                &Snapshot{xml:&out,heads:snap(&out)},
                &[vec![],vec![]],|id,v|mutation!=17 && id==104 && v=="4")
        }
        let pause="<note><rest/><duration>2</duration><voice>3</voice><type>quarter</type><staff>1</staff></note>";
        let cursor="<forward><duration>2</duration><voice>3</voice><staff>1</staff></forward>";
        let before=input.master_xml.replacen("</measure>",&format!("<backup><duration>4</duration></backup>{pause}</measure>"),1);
        let after=before.replace(pause,cursor).replacen("<voice>1</voice>","<voice>4</voice>",2);
        let mut output=after.clone();
        let original=Snapshot{xml:&before,heads:snap(&before)};
        let master=Snapshot{xml:&after,heads:snap(&after)};
        let start=after.find(cursor).expect("forward");
        let row=WrittenAdvance{bytes:start..start+cursor.len(),bar:1,at:0,end:2,unit:2,staff:1,voice:"3".into()};
        let mut proof=[vec![row.clone()],vec![row]];
        match mutation {
            1=>proof[0][0].bytes.start+=1,
            2=>proof[1][0].staff=2,
            3=>proof[1].clear(),
            4=>output=output.replacen("<voice>4</voice>","<voice>7</voice>",1),
            5=>output=output.replacen("<step>C</step>","<step>D</step>",1),
            6=>output=output.replacen("<stem>down","<stem>up",1),
            7=>output=output.replacen("begin</beam>","end</beam>",1),
            _=>()
        }
        let mut print=Snapshot{xml:&output,heads:snap(&output)};
        if mutation==8 {print.heads[0].part+=1;}
        project(&input.source,&[],&original,&master,&print,&proof,|id,voice|
            mutation!=9 && matches!(id,101|102) && voice=="4")
    }
    #[test]
    fn only_a_bound_change_can_reach_the_second_reader(){
        for n in [0,61] {
            let (_,_,groups,observed,_)=trial(n,0).unwrap();
            assert_eq!(groups.len(),1);
            assert_eq!(observed,[2,0,0,0]);
            for change in 1..=9 {assert!(trial(n,change).is_err(),"change {change}");}
        }
    }
    #[test]
    fn covered_alignment_after_backup_can_share_the_serialized_label() {
        let t=|n|Time::new(n,1).unwrap();
        let mut s=Score::default();
        s.bars.push(Bar{id:1,start:t(0),end:t(4)});
        s.events.push(Event{id:1,heads:vec![1],bar:1,staff:1,voice:"upper".into(),at:t(1),end:t(3),
            kind:EventKind::Head{midi:60,written:"C4".into()},print_note:None,visible:true,grace:None,chord:None});
        let mut w=WrittenAdvance{bytes:0..1,bar:1,at:1,end:3,unit:1,staff:1,voice:"upper".into()};
        // The XML reader has already bound the byte range before this stage.
        let check=|w:&WrittenAdvance|rests(&s,"<score-partwise/>",std::slice::from_ref(w));
        assert!(check(&w).is_ok());
        w.end=4;
        assert!(check(&w).is_err());
        w.end=3;
        w.staff=2;
        assert!(check(&w).is_err());
    }
    #[test]
    fn uncovered_time_is_not_an_alignment(){
        let i=crate::beispiel::input();
        let s=read_bound(&i.master_xml,&i,false,&[]).unwrap();
        let bar=&s.bars[0];
        let end=shifted(bar.start,1,1).unwrap();
        assert!(covered(&s,bar.id,1,bar.start,end));
        assert!(!covered(&s,bar.id,2,bar.start,end));
        assert!(!covered(&s,bar.id,1,end,end));
    }

    #[test]
    fn absence_is_bound_to_all_three_writers_and_the_whole_lane(){
        for n in [0,47] {
            let (_,_,_,observed,_)=trial(n,10).unwrap();
            assert_eq!(observed,[1,0,0,0]);
            for change in 11..=17 {assert!(trial(n,change).is_err(),"change {change}");}
        }
    }
    #[test]
    fn measured_prefix_ends_exactly_at_the_alignment(){
        let t=|n|Time::new(n,4).unwrap();
        let make=|a,b,v:&str|Span{at:t(a),end:t(b),advance:v.is_empty(),value:v.into(),display:String::new()};
        for k in [0,11] {
            let check=|value:&str,at,end|split_tail(
                &[make(k,k+3,value),make(at,end,"")],t(k),t(k+4));
            let dotted="<type>eighth</type><dot/>";
            assert!(check(dotted,k+3,k+4));
            assert!(!check("<type>eighth</type>",k+3,k+4));
            assert!(!check(dotted,k+2,k+4));
            assert!(!check(dotted,k+3,k+5));
            assert!(!check("",k+3,k+4));
        }
    }

    #[test]
    fn middle_alignment_needs_two_complete_written_sides(){
        let t=|n|Time::new(n,2).unwrap();
        let make=|a,b,v:&str|Span{at:t(a),end:t(b),advance:v.is_empty(),value:v.into(),display:String::new()};
        for k in [0,19] {
            let eighth="<type>eighth</type>";
            let check=|a,b,c,tail|split_middle(&[
                make(k,k+1,eighth),make(k+a,k+b,""),make(k+c,k+4,tail)
            ],t(k),t(k+4));
            assert!(check(1,3,3,eighth));
            assert!(!check(1,2,3,eighth));
            assert!(!check(2,3,3,eighth));
            assert!(!check(1,3,2,eighth));
            assert!(!check(1,3,3,""));
            assert!(!check(1,3,3,"<type>quarter</type>"));
        }
    }

    #[test]
    fn prefix_needs_one_exact_visible_remainder_chain(){
        let t=|n|Time::new(n,2).unwrap();
        let make=|a,b,v:&str|Span{at:t(a),end:t(b),advance:v.is_empty(),value:v.into(),display:String::new()};
        for k in [0,19] {
            let a=make(k,k+1,"");
            let b=make(k+1,k+2,"<type>eighth</type>");
            let c=make(k+2,k+4,"<type>quarter</type>");
            assert_eq!(split_prefix(&[a,b,c],t(k),t(k+4)),Some(3));
            for (at,end,name) in [(k,k+4,"<type>half</type>"),(k+1,k+4,"<type>quarter</type>"),
                (k+2,k+4,"<type>quarter</type>"),(k+1,k+4,"")]{
                assert!(split_prefix(&[make(k,k+1,""),make(at,end,name)],t(k),t(k+4)).is_none());
            }
        }
    }

    #[test]
    fn cyclic_voice_renames_are_simultaneous_and_never_merge() {
        let note=|id,voice:&str,head:bool|Event{id,bar:1,staff:1,voice:voice.into(),at:Time::new(0,1).unwrap(),
            end:Time::new(1,1).unwrap(),heads:if head{vec![id]}else{vec![]},
            kind:if head{EventKind::Head{midi:60,written:"C4".into()}}else{EventKind::Rest},
            visible:true,grace:None,chord:None,print_note:None};
        let original=||Score{events:vec![note(1,"a",true),note(2,"b",true),note(3,"a",false),note(4,"b",false)],..Score::default()};
        let mut a=original();
        let mut b=Score{events:vec![note(1,"b",true),note(2,"a",true)],..Score::default()};
        bind_silent_members(&mut a,&b).unwrap();
        assert_eq!((&*a.events[2].voice,&*a.events[3].voice),("b","a"));
        b.events[1].voice="b".into();
        let mut refused=original();
        assert!(bind_silent_members(&mut refused,&b).is_err());
        assert_eq!(refused.events,original().events);
        b.events[1].voice="a".into();
        b.events[0].staff=2;
        assert!(bind_silent_members(&mut refused,&b).is_err());
    }

}

#[path="satz_z1_stem_course.rs"]
pub mod stem_course;

