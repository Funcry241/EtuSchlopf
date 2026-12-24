//! A partial receipt for the written clock. Never a replacement for the
//! independent proofs of spelling, beams, rests, layout or printed output.
use super::*;

#[derive(Debug, PartialEq, Eq)]
pub struct TimeProof {
    attacks: usize,
    fragments: usize,
    ties: usize,
}
pub(super) fn check(left:&Score,right:&Score)->Outcome<TimeProof>{
    let a=ordinals(left);
    let b=ordinals(right);
    require(!a.is_empty() && a.keys().eq(b.keys()),"time proof: head population")?;
    let mut attacks=0;
    for (key,id) in &a {
        let x=left.event(*id);
        let y=right.event(b[key]);
        require(matches!((&x.kind,&y.kind),(EventKind::Head{midi:u,..},EventKind::Head{midi:v,..}) if u==v)
            && (x.bar,x.staff,x.at,x.end,x.grace.is_some())==(y.bar,y.staff,y.at,y.end,y.grace.is_some()),
            "time proof: changed fragment boundary or staff")?;
        attacks+=usize::from(key.1==0);
    }
    Ok(TimeProof{attacks,fragments:a.len(),ties:a.len()-attacks})
}

/// Check one real destination, including the whole tie chain of every active
/// source. No substitute cursor receipts are created for the other writer.
pub fn timed_pair(source:&[Source],origin:&Snapshot<'_>,dest:&Snapshot<'_>,advances:&[WrittenAdvance])->Outcome<TimeProof>{
    compare_clocks(source,origin,dest,advances,Comparison::Paired)
}
/// Read a clock after a separately attested, print-only rest retirement.
/// This returns no notation, geometry or permission to print.
pub fn timed_print(source:&[Source],origin:&Snapshot<'_>,dest:&Snapshot<'_>,advances:&[WrittenAdvance])->Outcome<TimeProof>{
    compare_clocks(source,origin,dest,advances,Comparison::Printed)
}
/// Keep the full notation reading separate from the time comparison.
pub fn printed_groups(source:&[Source],origin:&Snapshot<'_>,dest:&Snapshot<'_>,proof:&[WrittenAdvance])->Outcome<()>{
    compare_clocks(source,origin,dest,proof,Comparison::Groups).map(|_|())
}

/// Only the event clock. A separate selected print source and a full
/// notation reading remain mandatory for the three-document route.
pub fn master_clock(source:&[Source],origin:&Snapshot<'_>,dest:&Snapshot<'_>,steps:&[WrittenAdvance])->Outcome<TimeProof>{
    compare_clocks(source,origin,dest,steps,Comparison::Master)
}
enum Comparison { Paired, Printed, Groups, Master }
fn compare_clocks(source:&[Source],origin:&Snapshot<'_>,dest:&Snapshot<'_>,advances:&[WrittenAdvance],mode:Comparison)->Outcome<TimeProof>{
    let (a,orig)=origin.index()?;
    let (b,target)=dest.index()?;
    require(orig==target && parts(origin)==parts(dest),"time proof: changed lineage")?;
    let input=Input{
        source:source.to_vec(), master_xml:origin.xml.to_owned(),print_xml:dest.xml.to_owned(),
        warnings:Vec::new(),bindings:a.iter().map(|(&id,notes)| Binding{source:id,master_notes:notes.clone(),
            print_notes:b[&id].clone()}).collect(),
    };
    if matches!(mode,Comparison::Master){
        let first=bind_source(read::master_times(origin.xml,&[])?,&input,false)?;
        let second=bind_source(read::master_times(dest.xml,advances)?,&input,true)?;
        return check(&first,&second)
    }
    if matches!(mode,Comparison::Printed) {
        // Read both clocks by onset. A held pitch is not a new attack at an octave stop.
        let initial=bind_source(read::master_times(origin.xml,&[])?,&input,false)?;
        let next=read::neutral_times(dest.xml,advances)?;
        return check(&initial,&bind_source(next,&input,true)?)
    }
    let initial=read_bound(origin.xml,&input,false,&[])?;
    let reader=if matches!(mode,Comparison::Groups){read::neutral_clock}else{read::read_advances};
    let next=reader(dest.xml,Map::new(),advances).or_else(|_|{
        reader(dest.xml,from_original(&initial,&b)?,advances)
    })?;
    check(&initial,&bind_source(next,&input,true)?)
}

#[cfg(test)]
mod tests{
    use super::*;
    fn snapshot(xml:&str)->Snapshot<'_>{
        let doc=Document::parse(xml).unwrap();
        let heads=doc.descendants().filter(|n|n.has_tag_name("note")
            && n.children().any(|e|e.has_tag_name("pitch")))
            .zip([(101,0),(102,0),(103,0),(104,0),(103,1),(105,0)])
            .map(|(n,(source,part))|HeadReceipt{source,attack:source,fragment:source,part,bytes:n.range()}).collect();
        Snapshot{xml,heads}
    }
    #[test]
    fn real_ranges_and_the_entire_tied_clock_are_mandatory()->Outcome<()>{
        for offset in [0,11] {
            let input=crate::beispiel::shifted_input(offset);
            let xml=input.master_xml;
            let v=snapshot(&xml);
            let compare_sample_clock=|target:&Snapshot<'_>|timed_pair(&input.source,&v,target,&[]);
            assert_eq!(compare_sample_clock(&v)?,TimeProof{attacks:5,fragments:6,ties:1});
            for i in 0..5{
                let mut other=v.clone();
                match i{
                    0=>other.heads[0].bytes.start+=1,
                    1=>other.heads[1].attack+=1,
                    2=>other.heads[4].part+=1,
                    3=>other.heads.swap_remove(2).part+=1,
                    _=>other.heads[4].fragment+=10
                }
                assert!(compare_sample_clock(&other).is_err());
            }
            let mut lost=input.source.clone();lost[0].end=lost[1].end;
            assert!(timed_pair(&lost,&v,&v,&[]).is_err());
            for change in [xml.replacen("<pitch>","<pitch><alter>1</alter>",1),
                xml.replacen("</measure>","<forward><duration>2</duration></forward></measure>",1),
                xml.replacen("<staff>1</staff>","<staff>2</staff>",1)]{
                assert_ne!(change,xml);
                assert!(compare_sample_clock(&snapshot(&change)).is_err());
            }
        }
        Ok(())
    }
    #[test]
    fn a_private_clock_cannot_supply_a_missing_beam_or_cursor()->Outcome<()>{
        let step="<forward><duration>2</duration></forward>";
        let rest="<note><rest/><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>";
        for offset in [0,34] {
            let input=crate::beispiel::shifted_input(offset);
            let xml=input.master_xml;
            let source=snapshot(&xml);
            let printed=xml.replacen(rest,step,1);
            let other=printed.replacen(">end</beam>",">begin</beam>",1);
            assert_ne!(other,printed);
            for (dest,valid) in [(&printed,true),(&other,false)]{
                let target=snapshot(dest);
                let idx=dest.find(step).unwrap();
                let mut proof=[WrittenAdvance{bytes:idx..idx+step.len(),bar:1,at:0,end:2,unit:2,staff:2,voice:"2".to_owned()}];
                assert_eq!(timed_print(&input.source,&source,&target,&proof)?,TimeProof{attacks:5,fragments:6,ties:1});
                let open=xml.replacen(">end</beam>",">begin</beam>",1);
                assert!(timed_print(&input.source,&snapshot(&open),&target,&proof).is_ok());
                assert!(printed_groups(&input.source,&snapshot(&open),&target,&proof).is_err());
                assert_eq!(printed_groups(&input.source,&source,&target,&proof).is_ok(),valid);
                assert!(timed_pair(&input.source,&source,&target,&proof).is_err());
                assert!(timed_print(&input.source,&source,&target,&[]).is_err());
                proof[0].at+=1;
                assert!(timed_print(&input.source,&source,&target,&proof).is_err());
                proof[0].at-=1;
                proof[0].bytes.start+=1;
                assert!(timed_print(&input.source,&source,&target,&proof).is_err());
            }
        }
        Ok(())
    }
    #[test]
    fn independent_master_clock_never_certifies_an_open_beam(){
        for offset in [0,79] {
            let input=crate::beispiel::shifted_input(offset);
            let xml=input.master_xml.replacen(">end</beam>",">begin</beam>",1);
            let doc=snapshot(&xml);
            assert!(master_clock(&input.source,&doc,&doc,&[]).is_ok());
            assert!(timed_pair(&input.source,&doc,&doc,&[]).is_err());
            assert!(inspect_surface(&xml).is_err());
            let mut moved=doc.clone();
            moved.heads[0].fragment+=555;
            assert!(master_clock(&input.source,&doc,&moved,&[]).is_err());
        }
    }
    #[test]
    fn master_clock_requires_labelled_exact_advance(){
        let input=crate::beispiel::input();
        let pause="<note><rest/><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>";
        let forward="<forward><duration>2</duration><voice>2</voice><staff>2</staff></forward>";
        let xml=input.master_xml.replacen(pause,forward,1);
        let start=xml.find(forward).unwrap();
        let row=WrittenAdvance{bytes:start..start+forward.len(),bar:1,at:0,end:2,unit:2,staff:2,voice:"2".into()};
        let check=|rows:&[WrittenAdvance]|master_clock(&input.source,&snapshot(&input.master_xml),&snapshot(&xml),rows);
        assert!(check(std::slice::from_ref(&row)).is_ok());
        assert!(check(&[]).is_err());
        for mutation in 0..4{
            let mut wrong=row.clone();
            match mutation{0=>wrong.bytes.start+=1,1=>wrong.end+=1,2=>wrong.staff=1,_=>wrong.voice="1".into()}
            assert!(check(&[wrong]).is_err());
        }
    }
}
