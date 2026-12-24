//! Read-only observations at the validated cursor. Even an alignment
//! candidate remains blocked until its original writer supplies a receipt.
use super::*;

type Lane = (u8, String);
#[derive(Default)]
pub(in super::super) struct Ledger {
    bars: Map<Id, Vec<Mark>>,
    beginnings: Map<Id,i64>,
    advances: Vec<Window>,
    run: usize,
}

struct Mark {
    run: usize,
    lane: Lane,
    span: std::ops::Range<i64>,
    rest: bool,
    visible: bool,
    stop: bool,
    tied: bool,
}

#[derive(Clone)]
struct Window {
    bar: Id,
    run: usize,
    ordinal: usize,
    byte: usize,
    lane: Option<Lane>,
    span: std::ops::Range<i64>,
}

type Finding = (&'static str, &'static str);

fn covers(w: &Window, notes: &[&Mark]) -> bool {
    let mut through = w.span.start;
    let mut spans = notes.iter().map(|n| (n.span.start, n.span.end)).collect::<Vec<_>>();
    spans.sort_unstable();
    for (a,b) in spans {
        if a > through { break; }
        through = through.max(b);
    }
    through >= w.span.end
}

impl Ledger {
    pub(in super::super) fn begin(&mut self, bar:Id, at:i64) {
        self.beginnings.insert(bar,at);
    }

    pub(in super::super) fn rewind(&mut self) { self.run += 1; }

    pub(in super::super) fn note(&mut self, bar: Id, lane: Lane, span: std::ops::Range<i64>, rest: bool, n: Node<'_, '_>) {
        if span.is_empty() { return; }
        let mut stop = false;
        let mut tied = false;
        for t in n.descendants().filter(|x| x.has_tag_name("tie") || x.has_tag_name("tied")) {
            tied = true;
            stop |= matches!(t.attribute("type"), Some("stop" | "continue"));
        }
        self.bars.entry(bar).or_default().push(Mark {
            run: self.run, lane, span, rest, visible: n.attribute("print-object").unwrap_or("yes")=="yes",
            stop, tied,
        });
    }

    pub(in super::super) fn advance(&mut self, bar: Id, ordinal: usize, n: Node<'_, '_>, span: std::ops::Range<i64>) {
        let lane = match (one(n,"staff"),one(n,"voice")) {
            (Ok(None),Ok(None)) => None,
            _ => Some((val(n,"staff").ok().and_then(|v|v.parse().ok()).unwrap_or_default(),
                val(n,"voice").unwrap_or("").to_owned())),
        };
        self.advances.push(Window { bar, run: self.run, ordinal, byte: n.range().start, lane, span });
    }

    fn study(&self, w: &Window) -> Finding {
        let marks = self.bars.get(&w.bar).map_or(&[][..], Vec::as_slice);
        // Unlabelled time can only be examined under a unique local
        // hypothesis. Do not copy that label to the XML or its receipt.
        let lane = if let Some(l) = &w.lane {
            if l.0 == 0 || l.1.is_empty() { return ("offen","Bezug"); }
            l
        } else {
            let lanes = marks.iter().filter(|m| m.run == w.run).map(|m| &m.lane).collect::<Set<_>>();
            if lanes.len()!=1 {return ("offen","Bezug");}
            *lanes.first().expect("single lane")
        };
        let own = marks.iter().filter(|m| m.visible && &m.lane == lane).collect::<Vec<_>>();
        if own.iter().any(|m| m.span.start < w.span.end && w.span.start < m.span.end) {
            return (if covers(w,&own) {"D"} else {"offen"},"Eigenzeit");
        }
        let tones = own.into_iter().filter(|m| !m.rest).collect::<Vec<_>>();
        let Some(first) = tones.iter().map(|m|m.span.start).min() else {
            return ("offen","kein_Ton");
        };
        if tones.iter().any(|m|m.span.end <= w.span.start)
            && tones.iter().any(|m|w.span.end <= m.span.start) {
            return ("R1","innen");
        }
        let mut other = Map::<_, Vec<_>>::new();
        for n in marks.iter().filter(|m|m.visible && !m.rest && m.lane.0==lane.0 && &m.lane!=lane) {
            other.entry(&n.lane).or_default().push(n);
        }
        let mut filled = other.values().filter(|ns| covers(w,ns)).peekable();
        if filled.peek().is_none() {return ("R2","Deckung");}
        if self.beginnings.get(&w.bar)!=Some(&first)
            && !marks.iter().any(|m|m.visible && !m.rest && &m.lane!=lane && m.span.start==first && !m.stop) {
            return ("R3","Einsatz");
        }
        if tones.len()!=1 {return ("R","mehrfach");}
        if tones[0].tied {return ("R","Bindung");}
        if [w.bar.checked_sub(1),w.bar.checked_add(1)].into_iter().flatten().any(|i| {
            self.bars.get(&i).is_some_and(|near|near.iter().any(|m|!m.rest && &m.lane==lane))
        }) {return ("R","Nachbar");}
        if other.len()!=1 {return ("R","Gegenstimme");}
        ("A","Rand")
    }

    pub(super) fn finish(&self, log: &mut Local, complete: bool) {
        for w in &self.advances {
            let (class,why) = if complete {self.study(w)} else {("offen","Abbruch")};
            let scope = if w.lane.is_some() {"Feld"} else {"Lauf"};
            log.issue(w.bar, format!("F{}",w.ordinal), "Vorschub", "Pausenprojektion",
                format!("byte={} Lesart={class} Grund={why} Bezug={scope} Lauf={} Bereich={}..{} Spur={:?}",w.byte,w.run,w.span.start,w.span.end,w.lane));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mark(run:usize, staff:u8, voice:&str, at:i64, end:i64)->Mark {
        Mark {run,lane:(staff,voice.to_owned()),span:at..end,rest:false,visible:true,stop:false,tied:false}
    }
    fn sample(bar:Id,offset:i64)->(Ledger,Window) {
        let mut d=Ledger::default();
        d.bars.insert(bar,vec![
            mark(0,1,"u",offset,offset+2),mark(0,1,"u",offset+2,offset+3),
            mark(0,1,"u",offset+3,offset+4),mark(1,1,"t",offset+2,offset+3)
        ]);
        (d,Window {bar,run:1,ordinal:1,byte:0,lane:None,span:offset..offset+2})
    }
    #[test]
    fn both_edges_need_a_real_sounding_support() {
        for (bar,offset) in [(1,0),(8,73)] {
            let (mut d,mut w)=sample(bar,offset);
            let mut other=Window {span:offset+3..offset+4,..w.clone()};
            for slot in [&mut w,&mut other] {
                assert_eq!(d.study(slot).0,"A");
                slot.lane=Some((1,"t".to_owned()));
                assert_eq!(d.study(slot).0,"A");
            }
            d.bars.get_mut(&bar).unwrap().retain(|m|m.run==1);
            for slot in [&w,&other] {assert_eq!(d.study(slot).0,"R2");}
        }
    }
    #[test]
    fn an_inner_silence_is_rhythm_even_with_a_countervoice() {
        let (mut d,mut w)=sample(1,0);
        d.bars.get_mut(&1).unwrap().push(mark(1,1,"t",0,1));
        w.span=1..2;
        assert_eq!(d.study(&w).0,"R1");
    }
    #[test]
    fn no_partial_foreign_hidden_or_stitched_coverage() {
        for i in 0..5 {
            let (mut d,w)=sample(1,0);
            let ms=d.bars.get_mut(&1).unwrap();
            match i {
                0=>ms[0].span.end=1,
                1=>ms[0].lane.0=2,
                2=>ms[0].visible=false,
                3=>ms[0].rest=true,
                _=>{ms[0].span.end=1;ms.push(mark(2,1,"x",1,2));},
            }
            assert_eq!(d.study(&w).0,"R2");
        }
    }
    #[test]
    fn other_staff_or_measure_start_can_certify_entrance() {
        let (mut d,w)=sample(3,17);
        d.begin(3,17);
        let ms=d.bars.get_mut(&3).unwrap();
        ms[1].stop=true;
        ms.push(mark(2,2,"b",19,20));
        assert_eq!(d.study(&w).0,"A");
        d.bars.get_mut(&3).unwrap()[4].stop=true;
        assert_eq!(d.study(&w).0,"R3");
        let ms=d.bars.get_mut(&3).unwrap();
        ms[3].span=17..19;
        ms[0].stop=true;
        let w=Window{span:19..21,..w};
        assert_eq!(d.study(&w).0,"A");
    }
    #[test]
    fn held_or_tied_countertone_has_no_fresh_attack() {
        let (mut d,w)=sample(1,0);
        d.bars.get_mut(&1).unwrap()[1].stop=true;
        assert_eq!(d.study(&w).0,"R3");
        let ms=d.bars.get_mut(&1).unwrap();
        ms.remove(1);
        ms[0].span.end=3;
        assert_eq!(d.study(&w).0,"R3");
    }
    #[test]
    fn ambiguous_lane_own_overlap_and_lifetime_are_not_alignments() {
        for (i,want) in ["offen","D","R","R","R"].into_iter().enumerate() {
            let (mut d,w)=sample(3,0);
            let ms=d.bars.get_mut(&3).unwrap();
            match i {
                0=>ms.push(mark(1,2,"t",2,3)),
                1=>ms.push(mark(2,1,"t",0,2)),
                2=>ms[3].tied=true,
                3=>{d.bars.insert(4,vec![mark(1,1,"t",5,6)]);},
                _=>ms.push(mark(1,1,"t",3,4)),
            }
            assert_eq!(d.study(&w).0,want);
        }
    }
}
