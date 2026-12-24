//! Read-only census at the actual Z1 boundary. Never exports a Score, a
//! guessed source identity, a drawing or an approval. A partial input blocks
//! only the checks which need it. Counts are defects by edge and location.
use super::*;
#[path = "satz_z1_shape_evidence.rs"]
mod shapes;
#[path="satz_z1_cursor_beams.rs"]
mod cursor_beams;
use projection::stem_course::MasterPass;
#[path = "satz_z1_gap.rs"]
pub(super) mod gap;

#[derive(Default)]
pub(in crate::z1) struct Local {
    pub(super) gaps: gap::Ledger,
    issues: Set<String>,
    pub(super) unresolved: Set<Id>,
    groups_failed: bool,
    unreplayed_group: bool,
    pub(super) checked_onsets:bool,
    pub(super) rest_tails:Map<Id,(usize,Time)>,
    collisions: Map<Id,Vec<Id>>,
    replayed: Map<Id, Id>,
}

impl Local {
    pub(super) fn collision(&mut self, current:Id, peers:Vec<Id>){
        self.collisions.insert(current,peers);
    }
    pub(super) fn issue(&mut self, bar: Id, event: impl std::fmt::Display,
                        class: &str, owner: &str, detail: String) {
        let bar = if bar == 0 { "-".to_owned() } else { bar.to_string() };
        self.issues.insert(format!("Sperre\t{bar}\t{event}\t{class}\t{owner}\t{}",
            detail.replace(['\n', '\r', '\t'], " ")));
    }

    fn dependent(&mut self, class: &str, reason: &str) {
        self.issues.insert(format!("Folge\t-\t-\t{class}\tZ1\t{reason}"));
    }

    pub(super) fn onset(&mut self,bar:Id,id:Id,class:&str,detail:String){
        self.issues.insert(format!("Belegt\t{bar}\t{id}\t{class}\tOktavplanung\tSystemweite Oktavlinie nach Einsatz | {detail}"));
    }

    pub(super) fn group(&mut self, bar: Id, id: Id, why: Stop) {
        self.located(bar,id,why,String::new());
    }

    pub(in crate::z1) fn beam(&mut self,score:&Score,id:Id,level:u8,previous:Option<Id>,why:Stop){
        let e=score.event(id);
        let mut detail=format!(" Ebene={level} System={} Stimme={:?} Einsatz={}/{}",e.staff,e.voice,e.at.num,e.at.den);
        if let Some(prior)=previous{
            let left=score.event(prior);
            let order=if left.end==e.at{"direkt"}else if projection::before(left.end,e.at){"Abstand"}else{"Überlappung"};
            detail.push_str(&format!(" Vorgänger={prior} Ende={}/{} Lage={order}",left.end.num,left.end.den));
        }
        if let Some(prior)=previous && prior<id && score.event(prior).end==e.at {
            let others=score.events[prior as usize..id as usize-1].iter()
                .filter(|m|m.staff==e.staff && m.voice==e.voice && m.chord.is_none() && m.grace.is_none())
                .map(|m|m.id).collect::<Vec<_>>();
            if !others.is_empty(){detail.push_str(&format!(" Zwischenereignisse={others:?}"))}
        }
        if previous.is_none() && why==bad("missing beam start")
            && let Some(m)=score.events[..id as usize-1].iter().rev().find(|m|m.chord.is_none() && m.grace.is_none())
            && m.bar==e.bar && m.staff==e.staff && m.voice!=e.voice {
            detail.push_str(&format!(" VorherigerKopf={} Stimme={:?} Ende={}/{} Anschluss={}",
                m.id,m.voice,m.end.num,m.end.den,m.end==e.at));
        }
        self.located(e.bar,id,why,detail);
    }

    fn located(&mut self,bar:Id,id:Id,why:Stop,context:String){
        self.groups_failed = true;
        let detail = format!("{why:?}{context}");
        let (class, owner) = if detail.contains("beam") {
            ("Balkengruppe", "Balkenplanung")
        } else if detail.contains("tie") {
            ("Haltekette", "Bindungsplanung")
        } else {
            ("Gruppenbindung", "Z1.Gruppen")
        };
        if matches!(&why,Stop::Unresolved(reason) if matches!(reason.as_str(),
            "beam time gap"|"beam gap"|"missing beam start"|"duplicate beam"|"hook context"))
            && let Some(src)=self.replayed.get(&id) {
            self.issues.insert(format!("Belegt\t{bar}\t{id}\t{class}\t{owner}\tKurs Quelle={src} | {detail}"));
        } else {
            self.unreplayed_group = true;
            self.issue(bar, id, class, owner, detail);
        }
    }

    pub(super) fn end_group(&mut self, out: &Score, why: Stop) {
        self.unreplayed_group = true;
        if self.groups_failed && why == bad("open group at end") {
            self.dependent("Gruppenende", "vorheriger Gruppenfehler");
        } else {
            self.issue(out.bars.last().map_or(0, |b| b.id), "-", "Gruppenende",
                "Z1.Gruppen", format!("{why:?}"));
        }
        self.groups_failed = true;
    }

    fn emit(self, stage: &str, rows: &mut Vec<String>) {
        rows.extend(self.issues.into_iter().map(|line| format!("{stage}\t{line}")));
    }
}

pub(super) fn merge(track: &mut Map<i64, i64>, mut at: i64, mut end: i64) {
    if let Some((&a, &b)) = track.range(..=at).next_back() && b >= at {
        at = a;
        end = end.max(b);
    }
    while let Some((&a, &b)) = track.range(at..).next() && a <= end {
        track.remove(&a);
        end = end.max(b);
    }
    track.insert(at, end);
}

type Key = (Id, Id, Id, usize);
struct Surface {
    spellings:Set<Key>,
    score: Score,
    keys: Option<Map<Key, Id>>,
    unproven: Set<Id>,
    broken_links: bool,
    beam_replay: bool,
    additions: Set<(u8,Id,Id)>,
    collisions: Map<Id,Vec<Id>>,
    replayed: Map<Id,Id>,
    display_checked: bool,
    rest_base: Map<Id,String>,
    rest_tails:Map<Id,(usize,Time)>,
}

// A lane reader cannot reconstruct a beam across a voice switch. Only the
// complete, independently checked course can supply those links. Keep all
// other links from the separate reading, including ties, slurs and tuplets.
fn beam_link(kind: &LinkKind) -> bool {
    matches!(kind, LinkKind::Beam(_)) || matches!(kind, LinkKind::Other(k) if k.starts_with("hook:"))
}

fn bind_course_links(score: &mut Score, verified: &Score, keys: &Map<Key, Id>) -> bool {
    if verified.transit.is_none() || keys.is_empty() { return false; }
    let ids = keys.values().copied().collect::<Set<_>>();
    let heads = |s: &Score| s.events.iter().filter(|e| matches!(e.kind,EventKind::Head{..}))
        .map(|e| e.id).collect::<Set<_>>();
    if ids.len()!=keys.len() || ids!=heads(score) || ids!=heads(verified) { return false; }
    for (key,&id) in keys {
        let a=score.event(id);
        let b=verified.event(id);
        if b.heads!=[key.0] || (a.bar,a.staff,&a.voice,a.at,a.end,a.chord,a.grace)
            != (b.bar,b.staff,&b.voice,b.at,b.end,b.chord,b.grace) { return false; }
    }
    let checked=verified.links.iter().filter(|l| beam_link(&l.kind));
    if checked.clone().any(|l| l.events.is_empty() || l.events.iter().any(|i| !ids.contains(i))) {
        return false;
    }
    score.links.retain(|l| !beam_link(&l.kind));
    score.links.extend(checked.cloned());
    true
}

fn visit(input: Result<Snapshot<'_>, String>, stage: &str, rows: &mut Vec<String>, verified:Option<&Score>,edges:groups::Edges,live:bool) -> Option<Surface> {
    let mut local=Local::default();
    if let Some(score)=verified {
        local.checked_onsets=score.transit.as_ref().is_some_and(|t|t.display.is_none());
        for e in &score.events {
            if let [source]=e.heads.as_slice(){local.replayed.insert(e.id,*source);}
        }
    }
    let mut audit = Some(local);
    let mut rest_base=Map::new();
    let parsed = input.and_then(|s| {
        let confirmed=edges.iter().filter(|(_,(_,ids))| !ids.is_empty()).map(|(&(_,level),(_,ids))|(level,ids.clone())).collect::<Vec<_>>();
        let retry=Local::default();
        let score = match parse(s.xml, edges, &[], &mut audit){
            Ok(score)=>{
                for (level,ids) in confirmed{
                    let first=score.event(ids[0]);
                    if let Some(log)=audit.as_mut(){
                        log.issues.insert(format!("Belegt\t{}\t{}\tBalkengruppe\tBalkenplanung\tQuellkette Ebene={level} Köpfe={ids:?} Stimmwechsel | nur Inventar",first.bar,first.id));
                    }
                }
                score
            }
            Err(_) if !confirmed.is_empty()=>{
                audit=Some(retry);
                parse(s.xml,Map::new(),&[],&mut audit).map_err(|why|format!("{why:?}"))?
            }
            Err(why)=>return Err(format!("{why:?}")),
        };
        let keys = s.index().and_then(|_| {
            let docs = Document::parse(s.xml).map_err(|e| bad(e.to_string()))?;
            if verified.is_some() || live {rest_base=shapes::rests(&docs,s.xml);}
            let ord = docs.descendants().filter(|n| n.has_tag_name("note"))
                .enumerate().map(|(i, n)| (n.range().start, i as Id + 1)).collect::<Map<_,_>>();
            let mut keys = Map::new();
            for h in &s.heads {
                let id = *ord.get(&h.bytes.start).ok_or_else(|| bad("missing ordinal"))?;
                require(keys.insert((h.source,h.attack,h.fragment,h.part),id).is_none(), "multiple keys")?;
            }
            Ok(keys)
        });
        Ok((score, keys))
    });
    let mut log = audit?;
    std::mem::take(&mut log.gaps).finish(&mut log,parsed.is_ok());
    let found = match parsed {
        Ok((mut score, keys)) => {
            let beam_replay = verified.zip(keys.as_ref().ok())
                .is_some_and(|(v,k)| bind_course_links(&mut score,v,k));
            if let Err(why) = &keys {
                log.issue(0, "-", "Kopfbeleg", "Z1.Quellbindung", format!("{why:?}"));
            }
            let display_checked=verified.is_some_and(|s|s.transit.as_ref().is_some_and(|t|t.display.is_none()));
            let replayed=std::mem::take(&mut log.replayed);
            Some(Surface { spellings:Set::new(),score, rest_base, rest_tails:std::mem::take(&mut log.rest_tails), keys: keys.ok(), replayed, display_checked,
                collisions:std::mem::take(&mut log.collisions), unproven: std::mem::take(&mut log.unresolved),
                additions:Set::new(), beam_replay, broken_links: log.groups_failed && (!beam_replay || log.unreplayed_group) })
        }
        Err(why) => {
            let class = if stage == "E" && why == "no separate print source selected" {
                "Druckquelle"
            } else {
                "Lesestopp"
            };
            log.issue(0, "-", class, "Z1.Eingang", why);
            log.dependent("Restliche Lesung", "Eingang oder Zeitachse nicht gesichert");
            None
        }
    };
    log.emit(stage, rows);
    found
}

fn marks(s: &Score) -> Map<(Id, &'static str), Vec<Id>> {
    let mut by_bar = Map::new();
    for e in &s.events {
        let k = match &e.kind {
            EventKind::Head { .. } => continue,
            EventKind::Rest => "Pause",
            EventKind::Clef(_) => "Schlüssel",
            EventKind::Key(_) => "Tonart",
            EventKind::Meter(_) => "Taktart",
            EventKind::Tempo(_) => "Tempo",
            EventKind::Barline => "Taktstrich",
            EventKind::Text(_) => "Text",
            EventKind::Other(_) => "Zeichen",
        };
        by_bar.entry((e.bar, k)).or_insert_with(Vec::new).push(e.id);
    }
    by_bar
}

// These are exactly the child bytes compared by shape(). A difference
// in a stem or beam is not evidence that the note value changed.
fn shape_owner(before: &str, after: &str, rest: bool) -> &'static str {
    let pick = |shape: &str| {
        let xml = format!("<shape>{shape}</shape>");
        let doc = Document::parse(&xml).ok()?;
        let mut fields = Map::<String,Vec<String>>::new();
        for n in doc.root_element().children().filter(Node::is_element) {
            fields.entry(n.tag_name().name().into()).or_default().push(xml[n.range()].into());
        }
        Some(fields)
    };
    if let (Some(a), Some(b)) = (pick(before), pick(after)) {
        let tags = a.keys().chain(b.keys()).filter(|k| a.get(*k)!=b.get(*k))
            .map(String::as_str).collect::<Set<_>>();
        if tags.len()==1 {
            match tags.first().copied() {
                Some("stem") => return "Halsplanung",
                Some("beam") => return "Balkenplanung",
                Some("notations") => return "Notationszeichen",
                Some("accidental") => return "Vorzeichen",
                Some("rest") => return "Pausenprojektion",
                Some("notehead") => return "Notenkopf",
                Some("grace") => return "Vorschlagsbindung",
                Some("type" | "dot") => return "Notenwert",
                _ => (),
            }
        }
    }
    if rest { "Pausenprojektion" } else { "Notenschrift" }
}

// Only equivalent written pitches at the same displayed height class.
// An octave displacement alone cannot be treated as an enharmonic change.
fn enharmonic(left:&EventKind,right:&EventKind)->bool {
    fn height(name:&str)->Option<i32>{
        let (step,tail)=name.split_at_checked(1)?;
        let base=match step {"C"=>0,"D"=>2,"E"=>4,"F"=>5,"G"=>7,"A"=>9,"B"=>11,_=>return None};
        let split=tail.find(|c:char| c=='-' || c.is_ascii_digit())?;
        let alter=match &tail[..split] {""=>0,"#"=>1,"##"=>2,"b"=>-1,"bb"=>-2,_=>return None};
        Some(12*i32::from(tail[split..].parse::<i8>().ok()?)+base+alter)
    }
    match (left,right) {
        (EventKind::Head{midi:a,written:x},EventKind::Head{midi:b,written:y}) =>
            a==b && x!=y && height(x).is_some_and(|n|Some(n)==height(y)),
        _=>false,
    }
}

// A rest has no source id. Follow a complete change of lane only inside
// one staff and bar. Every head of the old and new lane must participate.
fn moved_silence(a:&Surface,b:&Surface,p:&Event,q:&Event,labels:&Set<Key>)->bool {
    if p.voice==q.voice || !p.visible || p.at==p.end || p.grace.is_some() || q.grace.is_some()
        || p.chord.is_some() || q.chord.is_some() {return false}
    let (Some(left),Some(right))=(&a.keys,&b.keys) else{return false};
    let lane=|e:&Event,v:&str| e.bar==p.bar && e.staff==p.staff && e.voice==v;
    let mut count=0;
    for (k,&id) in left {
        let old=a.score.event(id);
        let Some(&next)=right.get(k) else{return false};
        let new=b.score.event(next);
        if !lane(old,&p.voice) && !lane(new,&q.voice){continue}
        if !(lane(old,&p.voice) && lane(new,&q.voice)
            && (old.at,old.end)==(new.at,new.end) && old.visible && new.visible
            && old.at!=old.end && old.grace.is_none() && new.grace.is_none()
            && matches!((&old.kind,&new.kind),(EventKind::Head{midi:x,..},EventKind::Head{midi:y,..}) if x==y)
            && (labels.contains(k) || (a.replayed.get(&id)==Some(&k.0) && b.replayed.get(&next)==Some(&k.0)))) {return false}
        count+=1;
    }
    let complete=|s:&Score,v:&str|{
        let mut heads=0;
        let mut rests=Vec::new();
        for e in s.events.iter().filter(|e|lane(e,v)){
            match e.kind{
                EventKind::Head{..}=>{
                    if projection::before(e.at,p.end) && projection::before(p.at,e.end){return None}
                    heads+=1
                }
                EventKind::Rest if e.visible && e.at!=e.end=>rests.push((e.at,e.end)),
                _=>return None,
            }
        }
        (heads==count && count>0 && rests.iter().filter(|&&w|w==(p.at,p.end)).count()==1).then_some(rests)
    };
    complete(&a.score,&p.voice).is_some_and(|times|complete(&b.score,&q.voice)==Some(times))
}

fn compare(a: &Surface, b: &Surface, log: &mut Local, stems:bool, publication:bool, rests:&projection::course::RestEvidence,labels:&Set<Key>) {
    let mut ids = Map::new();
    let mut source = Map::new();
    if let (Some(left), Some(right)) = (&a.keys, &b.keys) {
        for key in left.keys().chain(right.keys()).collect::<Set<_>>() {
            match (left.get(key), right.get(key)) {
                (Some(&x), Some(&y)) => {
                    ids.insert(y, x);
                    source.insert(y, key);
                }
                (x, y) => {
                    let e = if let Some(&v) = x { a.score.event(v) } else if let Some(&v) = y {
                        b.score.event(v)
                    } else { continue };
                    log.issue(e.bar, e.id, "Quellfragment", "Z1.Quellbindung",
                        format!("Beleg={key:?} links={x:?} rechts={y:?}"));
                }
            }
        }
    } else {
        log.dependent("Kopfvergleich", "Quellbeleg fehlt");
    }
    let (left, right) = (marks(&a.score), marks(&b.score));
    for &(bar, role) in left.keys().chain(right.keys()).collect::<Set<_>>() {
        let x = left.get(&(bar,role)).map_or(&[][..], Vec::as_slice);
        let y = right.get(&(bar,role)).map_or(&[][..], Vec::as_slice);
        if x.len() != y.len() {
            if publication && role=="Pause" && rests.repartitioned.contains(&bar){
                log.issues.insert(format!("Belegt\t{bar}\t-\tBestand\tPause\tGleiche Pausenintervalle je Spur | links={x:?} rechts={y:?}"));
            }else{
                log.issue(bar, "-", "Bestand", role, format!("links={x:?} rechts={y:?}"));
            }
        } else {
            ids.extend(y.iter().copied().zip(x.iter().copied()));
        }
    }
    for (&y,&x) in &ids {
        let (p,q) = (a.score.event(x), b.score.event(y));
        let head = source.get(&y);
        let mut report = |class: &str, owner: &str, delta: String| {
            let key = head.map_or(String::new(), |k| format!(" Beleg={k:?}"));
            let aligned=(p.bar,p.at,p.end,p.staff,p.visible)==(q.bar,q.at,q.end,q.staff,q.visible);
            let pitched=head.is_some() && aligned && matches!((&p.kind,&q.kind),
                (EventKind::Head{midi:l,..},EventKind::Head{midi:r,..}) if l==r);
            let proven=pitched && head.is_some_and(|k| a.replayed.get(&x)==Some(&k.0)
                && b.replayed.get(&y)==Some(&k.0))
                ;
            let local_pitch=class=="Tonbezeichnung" && pitched && head.is_some_and(|k|a.spellings.contains(k));
            let shape=(class=="Kopfform" && pitched).then(||shapes::explain(
                &a.score.shapes[x as usize-1],&b.score.shapes[y as usize-1],stems,proven)).flatten();
            let placed=class=="Pausenform" && publication && aligned && p.visible && p.voice==q.voice
                && p.kind==EventKind::Rest && q.kind==EventKind::Rest
                && p.chord.is_none() && q.chord.is_none() && p.grace.is_none() && q.grace.is_none()
                && a.rest_base.get(&x).is_some_and(|s|b.rest_base.get(&y)==Some(s));
            let renamed=!publication && class=="Stimmkennung" && aligned
                && p.kind==EventKind::Rest && q.kind==EventKind::Rest
                && (rests.renamed.get(&x)==Some(&q.voice) || moved_silence(a,b,p,q,labels));
            let label=class=="Stimmkennung" && !publication && pitched && head.is_some_and(|k| labels.contains(k));
            let owner=shape.map_or(owner,|s|s.0);
            let reason=match (class,owner){
                ("Stimmkennung","Stimmserialisierung") if label=>Some("Stimmplan und Druck am selben Quellfragment bestätigt"),
                ("Stimmkennung","Stimmserialisierung") if renamed=>Some("gebundene Pausenstimme"),
                ("Stimmkennung","Stimmserialisierung")=>Some("gebundene Stimme"),
                ("Tonbezeichnung","Tonbuchstabierung") if (local_pitch || a.display_checked && b.display_checked)
                    && enharmonic(&p.kind,&q.kind)=>Some("enharmonisch"),
                ("Kopfform",_)=>shape.map(|s|s.1),
                ("Pausenform",_) if placed=>Some("nur Anzeigelage bei gleicher Stimme und Zeit"),
                _=>None,
            };
            let detail=format!("links={x}{key} {delta}");
            if (proven || local_pitch || shape.is_some() || placed || renamed || label) && let Some(why)=reason {
                log.issues.insert(format!("Belegt\t{}\t{y}\t{class}\t{owner}\t{why} | {detail}",q.bar));
            } else {
                log.issue(q.bar, y, class, owner, detail);
            }
        };
        if p.bar != q.bar || p.at != q.at || p.end != q.end {
            let mut delta=format!("{:?}..{:?} -> {:?}..{:?}",p.at,p.end,q.at,q.end);
            if p.kind==EventKind::Rest && q.kind==EventKind::Rest && p.visible && q.visible
                && (p.bar,p.at,p.staff,&p.voice)==(q.bar,q.at,q.staff,&q.voice)
                && let Some(&(ordinal,end))=b.rest_tails.get(&y) && end==p.end {
                delta.push_str(&format!(" | Pause + F{ordinal} endet zeitgleich, System={} Stimme={:?}, Schreibbeleg offen",q.staff,q.voice));
            }
            report("Zeit","Zeitplan",delta);
        }
        if p.voice != q.voice {
            report("Stimmkennung", "Stimmserialisierung", format!("{:?} -> {:?}",p.voice,q.voice));
        }
        if p.staff != q.staff {
            report("System", "Systemzuordnung", format!("{} -> {}",p.staff,q.staff));
        }
        if p.visible != q.visible {
            report("Sichtbarkeit", "Pausenprojektion", format!("{} -> {}",p.visible,q.visible));
        }
        if p.kind != q.kind && !a.unproven.contains(&x) && !b.unproven.contains(&y) {
            let (class, owner) = if head.is_some() {
                ("Tonbezeichnung", "Tonbuchstabierung")
            } else { ("Zeichen", "Zeichensetzung") };
            report(class, owner, format!("{:?} -> {:?}",p.kind,q.kind));
        }
        let (s,t) = (&a.score.shapes[x as usize - 1], &b.score.shapes[y as usize - 1]);
        if s != t {
            let (class, owner) = match &p.kind {
                EventKind::Head {..} => ("Kopfform",shape_owner(s,t,false)),
                EventKind::Rest => ("Pausenform",shape_owner(s,t,true)),
                _ => ("Zeichenform","Zeichensetzung"),
            };
            report(class, owner, format!("{s:?} -> {t:?}"));
        }
        if q.chord.is_none_or(|v| ids.contains_key(&v)) && p.chord != q.chord.map(|v| ids[&v]) {
            report("Akkord", "Akkordbildung", format!("{:?} -> {:?}",p.chord,q.chord));
        }
        if q.grace.is_none_or(|(v,_)| ids.contains_key(&v))
            && p.grace != q.grace.map(|(v,k)| (ids[&v],k)) {
            report("Vorschlag", "Vorschlagsbindung", format!("{:?} -> {:?}",p.grace,q.grace));
        }
    }
    if !a.unproven.is_empty() || !b.unproven.is_empty() {
        log.dependent("Tonbezeichnung", "Oktavgrenze an betroffenen Köpfen ungeklärt");
    }
    // Rest partitions and key changes are checked above. A changed count of
    // unrelated symbols must not hide an independently comparable group.
    let left_ids = ids.values().copied().collect::<Set<_>>();
    if a.broken_links || b.broken_links || left_ids.len()!=ids.len()
        || a.keys.is_none() || b.keys.is_none()
        || a.score.links.iter().any(|l| l.events.is_empty() || l.events.iter().any(|id| !left_ids.contains(id)))
        || b.score.links.iter().any(|l| l.events.is_empty() || l.events.iter().any(|id| !ids.contains_key(id))) {
        log.dependent("Gruppenvergleich", "Gruppen oder Zuordnung unvollständig");
        return;
    }
    let mut links = Map::<(String, Vec<Id>), i64>::new();
    let mut edges = Map::<(u8,Id,Id),i64>::new();
    for (surface,sign) in [(a,1),(b,-1)] {
        for link in &surface.score.links {
            let chain=link.events.iter().map(|id| if sign==1 {*id} else {ids[id]}).collect::<Vec<_>>();
            if let LinkKind::Beam(level)=link.kind && chain.len()>1 {
                for pair in chain.windows(2) {
                    *edges.entry((level,pair[0],pair[1])).or_default()+=sign;
                }
            } else {
                *links.entry((format!("{:?}",link.kind),chain)).or_default()+=sign;
            }
        }
    }
    let mut pending=b.additions.clone();
    for (edge @ (level,x,y),count) in edges {
        if count==0 {continue;}
        let bar=a.score.event(x).bar;
        if count == -1 && publication && a.beam_replay && b.beam_replay && pending.remove(&edge) {
            log.issues.insert(format!("Belegt\t{bar}\t{x}\tBalkengruppe\tBalkenplanung\tErweiterung Ebene={level} Köpfe={x},{y}"));
        } else {
            log.issue(bar,x,"Verbindung","Gruppenplanung",format!("Ebene={level} Köpfe={x},{y} Differenz={count}"));
        }
    }
    for (level,x,y) in pending {
        log.issue(0,x,"Verbindung","Gruppenplanung",format!("Unbenutzter Beleg Ebene={level} Köpfe={x},{y}"));
    }
    for ((kind, chain), count) in links {
        if count != 0 && let Some(&id) = chain.first() {
            log.issue(a.score.event(id).bar, id, "Verbindung", "Gruppenplanung",
                format!("links={chain:?} Typ={kind} Differenz={count}"));
        }
    }
}

/// Each column receives its own immutable writer receipt. Here and only here
/// fields of a partial reading may be compared without granting any authority.
pub fn inventory(inputs: [Result<Snapshot<'_>, String>; 3]) -> Vec<String> {
    inventory_with_stems(inputs,None)
}

pub fn inventory_with_stems(inputs:[Result<Snapshot<'_>,String>;3],stems:Option<&MasterPass<'_>>)->Vec<String>{
    inventory_impl(inputs,[None;3],stems,None,&[],Set::new())
}

/// Partial evidence only. This never changes the raw reader or its overlap veto.
pub fn inventory_with_voices(inputs:[Result<Snapshot<'_>,String>;3],stems:Option<&MasterPass<'_>>,
    owner:impl Fn(Id,&str)->bool)->Vec<String>{
    inventory_impl(inputs,[None;3],stems,Some(&owner),&[],Set::new())
}

// Called only inside the live three-way replay. The checked scores are
// borrowed for this exact set of source snapshots and never exported.
pub(in crate::z1) fn verified_inventory(docs:[&Snapshot<'_>;3],scores:[&Score;3],stems:Option<&MasterPass<'_>>,additions:Set<(u8,Id,Id)>)->Vec<String>{
    inventory_impl(docs.map(|s|Ok(s.clone())),scores.map(Some),stems,None,&[],additions)
}
// A raw source collision remains a blocker. Locate the same fragments
// on the two later surfaces without matching on pitch, time or ordinal.
fn trace_collisions(a:&Surface,b:&Surface,c:&Surface,rows:&mut [String]){
    if a.collisions.is_empty(){return}
    let (Some(left),Some(mid),Some(right))=(&a.keys,&b.keys,&c.keys) else{return};
    let inverse=left.iter().map(|(k,id)|(*id,*k)).collect::<Map<_,_>>();
    let invert=|k:&Map<Key,Id>|k.iter().map(|(key,id)|(*id,*key)).collect::<Map<_,_>>();
    let (master_ids,print_ids)=(invert(mid),invert(right));
    let track=|id:Id|->Option<(Key,String,Key)>{
        let key=inverse.get(&id)?;
        let p=a.score.event(id);
        let q=b.score.event(*mid.get(key)?);
        let r=c.score.event(*right.get(key)?);
        let identity=|e:&Event|match e.kind{
            EventKind::Head{midi,..}=>Some((e.bar,e.staff,e.at,e.end,e.visible,midi)),
            _=>None,
        };
        let base=identity(p)?;
        if !base.4 || identity(q)?!=base || identity(r)?!=base || q.voice!=r.voice
            || [p,q,r].iter().any(|e|e.grace.is_some()){return None}
        let carrier=*master_ids.get(&q.chord.unwrap_or(q.id))?;
        if print_ids.get(&r.chord.unwrap_or(r.id))!=Some(&carrier){return None}
        Some((*key,q.voice.clone(),carrier))
    };
    for row in rows {
        let f=row.split('\t').collect::<Vec<_>>();
        if f.len()!=7 || f[0]!="O" || f[4]!="Stimmüberlappung"{continue}
        let Some(id)=f[3].parse::<Id>().ok() else{continue};
        let Some(peers)=a.collisions.get(&id) else{continue};
        let Some((key,voice,carrier))=track(id) else{continue};
        let Some(other)=peers.iter().copied().map(track).collect::<Option<Vec<_>>>() else{continue};
        if !other.is_empty(){
            let status=if other.iter().all(|(_,v,_)|v!=&voice){"getrennt"}
                else if other.iter().all(|(_,v,k)|v!=&voice || *k==carrier){"Akkord"}
                else{"gleich"};
            row.push_str(&format!(" | Master+Druck={status} Beleg={key:?} Stimme={voice:?} Gegenereignisse={other:?}"));
        }
    }
}

type VoiceOwner<'a> = dyn Fn(Id,&str)->bool + 'a;

// A voice label can be checked independently of a later beam fault.
// Never place this partial evidence in replayed (also used for pitch and beams).
fn bound_labels(origin:&Surface,master:&Surface,print:&Surface,owner:&VoiceOwner<'_>)->Set<Key>{
    let mut result=Set::new();
    let (Some(a),Some(b),Some(c))=(&origin.keys,&master.keys,&print.keys) else{return result};
    if !a.keys().eq(b.keys()) || !a.keys().eq(c.keys())
        || !master.collisions.is_empty() || !print.collisions.is_empty(){return result}
    for (&key,&id) in a {
        let p=origin.score.event(id);
        let q=master.score.event(b[&key]);
        let r=print.score.event(c[&key]);
        let identity=|e:&Event|match e.kind{
            EventKind::Head{midi,..} if e.visible && e.grace.is_none() && e.at!=e.end =>
                Some((e.bar,e.staff,e.at,e.end,midi)),
            _=>None,
        };
        if let Some(base)=identity(p)
            && identity(q)==Some(base) && identity(r)==Some(base)
            && q.voice==r.voice && q.voice!=p.voice && owner(key.0,&q.voice){
            result.insert(key);
        }
    }
    result
}

pub(in crate::z1) fn direct_inventory(origin:&Snapshot<'_>,master:&Snapshot<'_>,
    a:&Score,b:&Score,stems:Option<&MasterPass<'_>>)->Vec<String>{
    // direct_master_source has checked the actual file byte for byte.
    // Re-read that same surface as E without minting a render transaction.
    verified_inventory([origin,master,master],[a,b,b],stems,Set::new())
}

pub fn inventory_with_sources(inputs:[Result<Snapshot<'_>,String>;3],stems:Option<&MasterPass<'_>>,
    sources:&[Source],owner:impl Fn(Id,&str)->bool)->Vec<String>{
    inventory_impl(inputs,[None;3],stems,Some(&owner),sources,Set::new())
}

// The three receipts must identify one complete written source. This proof
// cannot authorize a different voice, a displaced octave or a beam change.
fn bind_spellings(o:&mut Surface,m:&Surface,e:&Surface,sources:&[Source],owner:&VoiceOwner<'_>){
    let (Some(a),Some(b),Some(c))=(&o.keys,&m.keys,&e.keys) else{return};
    if !a.keys().eq(b.keys()) || !a.keys().eq(c.keys()){return}
    let by_id=sources.iter().map(|s|(s.id,s)).collect::<Map<_,_>>();
    if by_id.len()!=sources.len(){return}
    let mut chains=Map::<Id,Vec<Key>>::new();
    for &key in a.keys(){chains.entry(key.0).or_default().push(key);}
    for (id,mut keys) in chains{
        let Some(src)=by_id.get(&id) else{continue};
        if src.inactive.is_some(){continue}
        keys.sort_by_key(|k|k.3);
        let mut next=src.onset;
        if keys.iter().enumerate().all(|(i,k)|{
            let (p,q,r)=(o.score.event(a[k]),m.score.event(b[k]),e.score.event(c[k]));
            let bound=|s:&Surface,n:&Event| n.visible && n.grace.is_none() && n.at!=n.end
                && (p.bar,p.at,p.end,p.staff)==(n.bar,n.at,n.end,n.staff)
                && !s.unproven.contains(&n.id)
                && matches!(n.kind,EventKind::Head{midi,..} if midi==src.midi);
            let ok=k.3==i && p.at==next && bound(o,p) && bound(m,q) && bound(e,r)
                && q.kind==r.kind && q.voice==r.voice && (p.voice==q.voice || owner(id,&q.voice))
                && (p.kind==q.kind || enharmonic(&p.kind,&q.kind));
            next=p.end;
            ok
        }) && next==src.end{o.spellings.extend(keys);}
    }
}

fn inventory_impl(inputs:[Result<Snapshot<'_>,String>;3],checked:[Option<&Score>;3],stems:Option<&MasterPass<'_>>,owner:Option<&VoiceOwner<'_>>,sources:&[Source],additions:Set<(u8,Id,Id)>)->Vec<String>{
    let mut rows = Vec::new();
    let rest_proof=match (&inputs,checked){
        ([Ok(o),Ok(m),Ok(p)],[Some(a),Some(b),Some(c)])=>projection::course::rest_evidence([o,m,p],[a,b,c]),
        _=>projection::course::RestEvidence::default(),
    };
    // Keep the independent cross-voice chain check when the selected
    // master is also the print input. It prevents a false open lane at EOF.
    let same_file=matches!(&inputs,[_,Ok(m),Ok(e)] if m.xml==e.xml);
    let [oe,me,ee]=if checked[2].is_none() || same_file {
        cursor_beams::matched(&inputs)
    }else{std::array::from_fn(|_|Map::new())};
    let [o, m, e] = inputs;
    let (pair,full)=match (stems,&o,&m,&e){
        (Some(pass),Ok(x),Ok(y),Ok(z))=>{
            let all=pass.clone().compare([x,y,z]).is_ok();
            (all || pass.pair(x,y),all)
        }
        (Some(pass),Ok(x),Ok(y),_) =>(pass.pair(x,y),false),
        _=>(false,false),
    };
    let mut a = visit(o, "O", &mut rows,checked[0],oe,!sources.is_empty());
    let b = visit(m, "M", &mut rows,checked[1],me,!sources.is_empty());
    let mut c = visit(e, "E", &mut rows,checked[2],ee,!sources.is_empty());
    if let Some(print)=&mut c { print.additions=additions; }
    if !sources.is_empty() && let (Some(x),Some(y),Some(z),Some(check))=(&mut a,&b,&c,owner){
        bind_spellings(x,y,z,sources,check);
    }
    let mut labels=Set::new();
    if let (Some(origin),Some(master),Some(print))=(&a,&b,&c){
        if let Some(check)=owner { labels=bound_labels(origin,master,print,check); }
        trace_collisions(origin,master,print,&mut rows);
    }
    for (stage, left, right) in [("O-M", &a, &b), ("M-E", &b, &c)] {
        let mut log = Local::default();
        match (left, right) {
            (Some(l),Some(r)) => compare(l, r, &mut log,if stage=="O-M"{pair}else{full},stage=="M-E",&rest_proof,&labels),
            _ => log.dependent("Vergleich", "Eingang oder Zeitachse nicht gesichert"),
        }
        log.emit(stage, &mut rows);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot(xml: &str) -> Snapshot<'_> {
        let doc = Document::parse(xml).unwrap();
        let notes = doc.descendants().filter(|n| n.has_tag_name("note")).collect::<Vec<_>>();
        let mut heads = Vec::new();
        for b in crate::beispiel::input().bindings {
            for (part, &i) in b.master_notes.iter().enumerate() {
                heads.push(HeadReceipt {source:b.source, attack:b.source, fragment:b.source, part, bytes:notes[i].range()});
            }
        }
        Snapshot {xml,heads}
    }

    #[test]
    fn equal_inputs_do_not_manufacture_differences() {
        let input = crate::beispiel::shifted_input(31);
        let s = snapshot(&input.master_xml);
        assert!(inventory([Ok(s.clone()), Ok(s.clone()), Ok(s)]).is_empty());
    }
    #[test]
    fn two_cursors_and_a_later_change_leave_the_first_gate_closed() {
        for offset in [0,53] {
            let input = crate::beispiel::shifted_input(offset);
            let one = "<forward><duration>2</duration><voice>2</voice><staff>2</staff></forward><backup><duration>2</duration></backup>";
            let xml = input.master_xml.replace("<note><rest/>",&format!("{one}{one}<note><rest/>"))
                .replace("<stem>down</stem>","<stem>up</stem>");
            let a = snapshot(&input.master_xml);
            let b = snapshot(&xml);
            let rows = inventory([Ok(a.clone()),Ok(b.clone()),Ok(b.clone())]);
            assert_eq!(rows.iter().filter(|r| r.starts_with("M\tSperre") && r.contains("\tVorschub\t")).count(),2);
            assert!(rows.iter().any(|r| r.starts_with("O-M\tSperre") && r.contains("\tKopfform\t")));
            assert!(plan_with_origin(&input.source,&[],a,b.clone(),b).is_err());
        }
    }
    #[test]
    fn missing_receipts_affect_only_dependent_comparisons() {
        let input = crate::beispiel::input();
        let a = snapshot(&input.master_xml);
        let mut b = a.clone();
        b.heads[0].bytes.end -= 1;
        let rows = inventory([Ok(a.clone()),Ok(a),Ok(b)]);
        assert!(rows.iter().any(|r| r.starts_with("E\tSperre") && r.contains("Kopfbeleg")));
        assert!(rows.iter().any(|r| r.starts_with("M-E\tFolge")));
        assert!(!rows.iter().any(|r| r.starts_with("O-M\t")));
    }
    #[test]
    fn independent_edge_survives_absent_origin() {
        let input = crate::beispiel::input();
        let xml = input.master_xml.replace("<stem>down</stem>","<stem>up</stem>");
        let rows = inventory([Err("missing".into()),Ok(snapshot(&input.master_xml)),Ok(snapshot(&xml))]);
        assert!(rows.iter().any(|r| r.starts_with("O-M\tFolge")));
        assert!(rows.iter().any(|r| r.starts_with("M-E\tSperre") && r.contains("Kopfform")));
    }
    #[test]
    fn stem_and_beam_are_not_misattributed_to_duration() {
        assert_eq!(shape_owner("<stem>up</stem>","<stem>down</stem>",false),"Halsplanung");
        assert_eq!(shape_owner("<beam>begin</beam>","",false),"Balkenplanung");
    }
    #[test]
    fn nested_and_reverse_intervals_keep_the_enclosing_end() {
        let mut t = Map::new();
        for (a,b) in [(7,12),(1,5),(2,3),(4,9)] { merge(&mut t,a,b); }
        assert_eq!(t,Map::from([(1,12)]));
    }
    #[test]
    fn enharmonics_require_the_same_written_and_sounding_height() {
        let head=|midi,w:&str| EventKind::Head{midi,written:w.into()};
        for (x,y) in [("A#4","Bb4"),("B#3","C4"),("Cb4","B3"),("G##4","A4"),("Ebb4","D4")]{
            assert!(enharmonic(&head(60,x),&head(60,y)));
            assert!(!enharmonic(&head(60,x),&head(61,y)));
        }
        for y in ["C5","B#4","C4","C","H4",""]{
            assert!(!enharmonic(&head(60,"C4"),&head(60,y)));
        }
    }

    #[test]
    fn live_spelling_needs_matching_source_clock_and_print(){
        let input=crate::beispiel::input();
        let other=input.master_xml.replacen("<step>C</step><octave>5</octave>",
            "<step>B</step><alter>1</alter><octave>4</octave>",1);
        let a=snapshot(&input.master_xml);
        let b=snapshot(&other);
        let run=|sources:&[Source],print:&Snapshot<'_>|{
            let rows=inventory_with_sources([Ok(a.clone()),Ok(b.clone()),Ok(print.clone())],None,sources,|_,_|false);
            rows.iter().any(|r|r.starts_with("O-M\tBelegt") && r.contains("Tonbezeichnung"))
        };
        assert!(run(&input.source,&b));
        assert!(!run(&input.source,&a));
        let mut wrong=input.source.clone();
        wrong[0].end=wrong[1].end;
        assert!(!run(&wrong,&b));
        wrong[0].end=input.source[0].end;
        wrong[0].midi+=1;
        assert!(!run(&wrong,&b));
    }

    #[test]
    fn raw_read_cannot_certify_itself_or_hide_other_failures() {
        let mut raw=Local::default();
        raw.group(2,7,bad("beam gap"));
        assert!(raw.issues.iter().all(|s|s.starts_with("Sperre")));
        raw.replayed.insert(7,42);
        raw.group(2,7,bad("beam time gap"));
        raw.group(2,7,bad("tie gap"));
        raw.group(2,8,bad("duplicate beam"));
        assert_eq!(raw.issues.iter().filter(|s|s.starts_with("Belegt")).count(),1);
        assert_eq!(raw.issues.len(),4);
    }

    #[test]
    fn changed_head_voice_requires_frozen_owner_and_exact_print_readback(){
        use projection::course::{verify_beam_course,Passage};
        let input=crate::beispiel::input();
        let master=input.master_xml.replacen("<voice>2</voice>","<voice>4</voice>",2);
        let a=snapshot(&input.master_xml);
        let b=snapshot(&master);
        let pair=[vec![],vec![]];
        let run=|allow:bool,print:&Snapshot<'_>|verify_beam_course(&input.source,&[],[&a,&b,print],
            Passage::Paired(&pair),&[],|id,v|allow && id==104 && v=="4");
        assert!(run(false,&b).is_err());
        assert!(run(true,&a).is_err());
        let report=run(true,&b).unwrap();
        assert_eq!(report.inventory.iter().filter(|r|r.contains("\tBelegt\t")&&r.contains("Stimmkennung")&&r.contains("Beleg=")).count(),1);
        assert_eq!(report.inventory.iter().filter(|r|r.contains("\tBelegt\t")&&r.contains("gebundene Pausenstimme")).count(),1);
    }

    #[test]
    fn local_rest_voice_requires_a_complete_owned_lane(){
        let input=crate::beispiel::input();
        let other=input.master_xml.replacen("<voice>2</voice>","<voice>4</voice>",2);
        let a=snapshot(&input.master_xml);
        let b=snapshot(&other);
        let run=|allow:bool,print:Snapshot<'_>|inventory_with_voices(
            [Ok(a.clone()),Ok(b.clone()),Ok(print)],None,|id,v|allow && id==104 && v=="4")
            .iter().filter(|r|r.contains("gebundene Pausenstimme")).count();
        assert_eq!(run(true,b.clone()),1);
        assert_eq!(run(false,b.clone()),0);
        assert_eq!(run(true,a.clone()),0);
        let mut stale=snapshot(&other);
        stale.heads[0].attack+=99;
        assert_eq!(run(true,stale),0);
    }

    #[test]
    fn independent_voice_label_requires_owner_and_both_destinations(){
        let input=crate::beispiel::input();
        let other=input.master_xml.replacen("<voice>2</voice>","<voice>4</voice>",2);
        let a=snapshot(&input.master_xml);
        let b=snapshot(&other);
        let run=|allow:bool,print:Snapshot<'_>|inventory_with_voices(
            [Ok(a.clone()),Ok(b.clone()),Ok(print)],None,|id,v|allow && id==104 && v=="4")
            .iter().filter(|r|r.contains("Stimmplan und Druck")).count();
        assert_eq!(run(true,b.clone()),1);
        assert_eq!(run(false,b.clone()),0);
        assert_eq!(run(true,a.clone()),0);
        let mut stale=b.clone();
        stale.heads[0].attack+=99;
        assert_eq!(run(true,stale),0);
    }

    #[test]
    fn overlap_tracks_both_heads_across_serialization_without_permission(){
        let input=crate::beispiel::input();
        let lower="<octave>3</octave></pitch><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff>";
        let upper=lower.replace("<staff>2","<staff>1");
        let a=input.master_xml.replace(lower,&upper.replace("<voice>2","<voice>1"));
        let b=input.master_xml.replace(lower,&upper);
        let rows=inventory([Ok(snapshot(&a)),Ok(snapshot(&b)),Ok(snapshot(&b))]);
        let clash=rows.iter().find(|r|r.contains("Stimmüberlappung")).unwrap();
        assert!(clash.starts_with("O\tSperre") && clash.contains("Master+Druck=getrennt"));
        let mut stale=snapshot(&b);
        stale.heads[0].bytes.end+=1;
        let unknown=inventory([Ok(snapshot(&a)),Ok(snapshot(&b)),Ok(stale)]);
        assert!(!unknown.iter().any(|r|r.contains("Master+Druck=")));
    }

    #[test]
    fn simultaneous_heads_need_the_same_carrier_on_both_destinations(){
        for bar in [2,37,u16::MAX] {
        let notes=|sep:&str|format!(r#"<score-partwise><part id="P1"><measure number="{bar}">
            <attributes><divisions>1</divisions><staves>2</staves></attributes>
            <note><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><type>quarter</type><staff>1</staff></note>
            {sep}<pitch><step>E</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><type>quarter</type><staff>1</staff></note>
            </measure></part></score-partwise>"#);
        let raw=notes("<backup><duration>1</duration></backup><note>");
        let grouped=notes("<note><chord/>");
        fn snap(xml:&str) -> Snapshot<'_> {
            let d=Document::parse(xml).unwrap();
            let heads=d.descendants().filter(|n|n.has_tag_name("note")).enumerate()
                .map(|(i,n)|HeadReceipt{source:i as Id+1,attack:i as Id+1,fragment:i as Id+1,part:0,bytes:n.range()}).collect();
            Snapshot{xml,heads}
        }
        let a=snap(&raw);
        let b=snap(&grouped);
        let rows=inventory([Ok(a.clone()),Ok(b.clone()),Ok(b.clone())]);
        assert!(rows.iter().any(|x|x.starts_with("O\tSperre") && x.contains("Master+Druck=Akkord")),"{rows:?}");
        let wrong=inventory([Ok(a.clone()),Ok(b),Ok(a)]);
        assert!(!wrong.iter().any(|x|x.contains("Master+Druck=Akkord")));
        }
    }

    #[test]
    fn a_tie_cannot_respell_its_continuation(){
        let input=crate::beispiel::input();
        let altered=input.master_xml.replace(
            "<step>E</step><octave>5</octave></pitch><duration>2</duration><tie type=\"stop\"",
            "<step>F</step><alter>-1</alter><octave>5</octave></pitch><duration>2</duration><tie type=\"stop\"");
        assert_ne!(input.master_xml,altered);
        assert!(read(&altered,Map::new()).is_err());
    }

    #[test]
    fn missing_print_cannot_erase_or_extend_a_master_receipt(){
        let original=crate::beispiel::input().master_xml;
        let written=original.replacen("<stem>down</stem>","<stem>up</stem>",1);
        let pass=projection::stem_course::observe(&original,&written).unwrap();
        let a=snapshot(&original);
        let b=snapshot(&written);
        let rows=inventory_with_stems([Ok(a.clone()),Ok(b.clone()),Err("no separate print source selected".into())],Some(&pass));
        assert!(rows.iter().any(|r|r.starts_with("O-M\tBelegt") && r.contains("Kopfform")));
        assert!(rows.iter().any(|r|r.starts_with("E\tSperre") && r.contains("Druckquelle")));
        let raw=inventory([Ok(a.clone()),Ok(b.clone()),Ok(a.clone())]);
        assert_eq!(raw.iter().filter(|r|r.contains("\tSperre")&&r.contains("Kopfform")).count(),2);
        let all=inventory_with_stems([Ok(a.clone()),Ok(b.clone()),Ok(a)],Some(&pass));
        assert_eq!(all.iter().filter(|r|r.contains("\tBelegt")&&r.contains("Kopfform")).count(),2);
    }
    #[test]
    fn unchanged_receipt_cannot_explain_a_reversed_stem(){
        let original=crate::beispiel::input().master_xml;
        let written=original.replacen("<stem>down</stem>","<stem>up</stem>",1);
        let pass=projection::stem_course::observe(&original,&original).unwrap();
        let a=snapshot(&original);
        let rows=inventory_with_stems([Ok(a.clone()),Ok(snapshot(&written)),Ok(a)],Some(&pass));
        assert_eq!(rows.iter().filter(|r|r.contains("\tSperre")&&r.contains("Kopfform")).count(),2);
    }
    #[test]
    fn replay_binds_the_rest_by_staff_voice_and_time(){
        use projection::course::{verify_beam_course,Passage};
        let input=crate::beispiel::input();
        let print=input.master_xml.replacen("<rest/>","<rest><display-step>B</display-step><display-octave>4</display-octave></rest>",1);
        let a=snapshot(&input.master_xml);
        let b=snapshot(&print);
        let pair=[vec![],vec![]];
        let report=verify_beam_course(&input.source,&[],[&a,&a,&b],Passage::Paired(&pair),&[],|_,_|false).unwrap();
        assert!(report.inventory.iter().any(|r|r.starts_with("M-E\tBelegt")&&r.contains("Pausenform")));
        assert!(inventory([Ok(a.clone()),Ok(a),Ok(b)]).iter().any(|r|r.starts_with("M-E\tSperre")&&r.contains("Pausenform")));
    }
    fn octave_rows(bar:u16,checked:bool,wide:bool)->Vec<String>{
        let tag=if wide{""}else{"<voice>1</voice>"};
        let xml=format!(r#"<score-partwise><part id="P1"><measure number="{bar}">
        <attributes><divisions>1</divisions><staves>2</staves></attributes>
        <direction><direction-type><octave-shift type="down" number="1"/></direction-type>{tag}<staff>1</staff></direction>
        <note><pitch><step>C</step><octave>6</octave></pitch><duration>1</duration><voice>1</voice><type>quarter</type><staff>1</staff></note>
        <direction><direction-type><octave-shift type="stop" number="1"/></direction-type>{tag}<staff>1</staff></direction>
        <backup><duration>1</duration></backup>
        <note><pitch><step>E</step><octave>6</octave></pitch><duration>2</duration><voice>2</voice><type>half</type><staff>1</staff></note>
        </measure></part></score-partwise>"#);
        let doc=Document::parse(&xml).unwrap();
        let heads=doc.descendants().filter(|n|n.has_tag_name("note")).enumerate()
            .map(|(i,n)|HeadReceipt{source:i as Id+1,attack:i as Id+1,fragment:i as Id+1,part:0,bytes:n.range()}).collect();
        let score=beam_course(&xml,Map::new(),&[],false).unwrap();
        let mut rows=vec![];
        let view=Snapshot{xml:&xml,heads};
        if wide {
            let t=|n|Time::new(n,1).unwrap();
            let mut input=[Source{id:1,onset:t(0),end:t(1),midi:84,inactive:None},
                Source{id:2,onset:t(0),end:t(2),midi:88,inactive:None}];
            assert!(projection::master_clock(&input,&view,&view,&[]).is_ok());
            assert!(projection::timed_pair(&input,&view,&view,&[]).is_err());
            let (_,_,direct)=projection::course::direct_master_source(&input,&view,&view,
                xml.as_bytes(),&[],|_,_|false,None).unwrap();
            assert!(direct.iter().any(|r|r.contains("Oktavstimme") && r.contains("Belegt")));
            assert!(direct.iter().any(|r|r.starts_with("E\tBelegt") && r.contains("Oktavstimme")));
            assert!(!direct.iter().any(|r|r.starts_with("E\tSperre") || r.contains("\tFolge\t")));
            assert!(projection::course::direct_master_source(&input,&view,&view,
                &xml.as_bytes()[1..],&[],|_,_|false,None).is_err());

            input[1].end=t(1);
            assert!(projection::master_clock(&input,&view,&view,&[]).is_err());
        }
        visit(Ok(view),"O",&mut rows,checked.then_some(&score),Map::new(),false).unwrap();
        rows
    }
    #[test]
    fn held_note_and_two_voices_need_confirmed_staff_octave(){
        for bar in [2,37,u16::MAX]{for checked in [true,false]{
            let rows=octave_rows(bar,checked,true);
            for class in ["Oktavgrenze","Oktavstimme"]{
                assert!(rows.iter().any(|r|r.contains(class)&&r.contains(if checked{"Belegt"}else{"Sperre"})),"{rows:?}");
            }
        }}
    }
    #[test]
    fn voice_specific_octave_cannot_claim_second_voice(){
        for bar in [3,65,u16::MAX]{let rows=octave_rows(bar,true,false);
        assert!(rows.iter().any(|r|r.contains("Sperre") && r.contains("Oktavstimme")));
        assert!(!rows.iter().any(|r|r.contains("Belegt")));}
    }
    #[test]
    fn exact_rest_tail_explains_time_without_clearing_it(){
        let original=crate::beispiel::input().master_xml;
        let old="<note><rest/><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>";
        for (voice,staff,len,hit) in [(2,2,1,true),(1,2,1,false),(2,1,1,false),(2,2,2,false)]{
            let part=old.replace("quarter","eighth").replace("<duration>2","<duration>1");
            let reset=if len==2{"<backup><duration>1</duration></backup>"}else{""};
            let xml=original.replace(old,&format!("{part}<forward><duration>{len}</duration><voice>{voice}</voice><staff>{staff}</staff></forward>{reset}"));
            let rows=inventory([Ok(snapshot(&original)),Ok(snapshot(&xml)),Err("absent".into())]);
            let found=rows.iter().find(|r|r.starts_with("O-M\tSperre") && r.contains("\tZeit\t")).unwrap_or_else(||panic!("{voice} {staff} {len} {rows:?}"));
            assert_eq!(found.contains("Pause + F1"),hit);
            assert!(rows.iter().any(|r|r.starts_with("M\tSperre") && r.contains("Vorschub")));
        }
    }
    #[test]
    fn a_beam_fault_does_not_spread_to_later_notes(){
        for shift in [0,47] {
            let input=crate::beispiel::shifted_input(shift);
            let xml=input.master_xml.replacen(">end</beam>",">begin</beam>",1);
            let rows=inventory([Ok(snapshot(&xml)),Err("missing".into()),Err("missing".into())]);
            let groups=rows.iter().filter(|r|r.contains("\tBalkengruppe\t")).collect::<Vec<_>>();
            assert_eq!(groups.len(),2,"{groups:?}");
            assert!(groups.iter().all(|r|r.contains("Ebene=1") && r.contains("Vorgänger=") && r.contains("Sperre")));
            assert!(inspect_surface(&xml).is_err());
        }
    }
    #[test]
    fn orphaned_continuation_does_not_create_a_link(){
        let input=crate::beispiel::input();
        let xml=input.master_xml.replacen(">begin</beam>",">continue</beam>",1);
        let mut log=Some(Local::default());
        let score=parse(&xml,Map::new(),&[],&mut log).unwrap();
        assert!(!score.links.iter().any(|l|matches!(l.kind,LinkKind::Beam(_))));
        let audit=log.unwrap();
        assert!(audit.groups_failed);
        assert_eq!(audit.issues.iter().filter(|r|r.contains("missing beam start")).count(),1);
        assert!(inspect_surface(&xml).is_err());
    }

    #[test]
    fn unrelated_rest_partition_must_not_hide_a_missing_link() {
        for offset in [0,31] {
            let input=crate::beispiel::shifted_input(offset);
            let half=r#"<note><rest measure="yes"/><duration>4</duration><voice>2</voice><type>half</type><staff>2</staff></note>"#;
            let quarter="<note><rest/><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>";
            let split=input.master_xml.replace(half,&quarter.repeat(2));
            let original=snapshot(&input.master_xml);
            let mut rows=Vec::new();
            let a=visit(Ok(original),"O",&mut rows,None,Map::new(),false).unwrap();
            let mut b=visit(Ok(snapshot(&split)),"M",&mut rows,None,Map::new(),false).unwrap();
            assert_ne!(a.score.events.len(),b.score.events.len());
            b.score.links.retain(|l| !matches!(l.kind,LinkKind::Beam(_)));
            let check=|b:&Surface|{
                let mut log=Local::default();
                compare(&a,b,&mut log,false,false,&Default::default(),&Set::new());
                log.issues
            };
            let issues=check(&b);
            assert!(issues.iter().any(|r|r.contains("\tVerbindung\t")));
            assert!(issues.iter().any(|r|r.contains("\tBestand\tPause")));
            assert!(!issues.iter().any(|r|r.contains("Gruppenvergleich")));
            b.score.links[0].events.push(Id::MAX);
            assert!(check(&b).iter().any(|r|r.contains("Gruppenvergleich")));
        }
    }

    #[test]
    fn extension_needs_one_exact_edge_per_level_and_direction() {
        let input=crate::beispiel::input();
        let surface=||visit(Ok(snapshot(&input.master_xml)),"M",&mut Vec::new(),None,Map::new(),false).unwrap();
        let mut a=surface();
        let mut b=surface();
        a.beam_replay=true;
        b.beam_replay=true;
        let mut extra=b.score.links.iter().find(|l|matches!(l.kind,LinkKind::Beam(1))).unwrap().clone();
        let (x,y)=(extra.events[0],extra.events[1]);
        extra.kind=LinkKind::Beam(2);
        b.score.links.push(extra.clone());
        let check=|b:&Surface|{
            let mut log=Local::default();
            compare(&a,b,&mut log,false,true,&Default::default(),&Set::new());
            log.issues.iter().any(|r|r.starts_with("Sperre"))
        };
        assert!(check(&b));
        for key in [(1,x,y),(2,y,x),(2,x,y)] {
            b.additions=Set::from([key]);
            assert_eq!(check(&b),key!=(2,x,y));
        }
        b.score.links.push(extra);
        assert!(check(&b));
    }

    #[test]
    fn direct_source_requires_exact_file_and_authorized_beam_switch(){
        for shift in [0,37]{
            let sample=crate::beispiel::shifted_input(shift);
            let xml=sample.master_xml.replacen("<voice>1</voice>","<voice>3</voice>",1);
            let a=snapshot(&sample.master_xml);
            let check=|data:&str,bytes:&[u8],allow:bool|
                projection::course::direct_master_source(&sample.source,&a,&snapshot(data),bytes,&[],
                    |_,v|allow && v=="3",None);
            let (_,_,rows)=check(&xml,xml.as_bytes(),true).unwrap();
            assert!(!rows.iter().any(|r| r.contains("\tFolge\t") || r.starts_with("E\tSperre") || r.starts_with("M-E\tSperre")), "{rows:?}");
            assert!(check(&xml,xml.as_bytes(),false).is_err());
            assert!(check(&xml,sample.master_xml.as_bytes(),true).is_err());
            let bad=xml.replace("end</beam>","continue</beam>");
            assert!(check(&bad,bad.as_bytes(),true).is_err());
        }
    }

    #[test]
    fn exact_chain_requires_origin_and_unchanged_member_identity(){
        for shift in [0,37]{
            let sample=crate::beispiel::shifted_input(shift);
            let xml=sample.master_xml.replacen("<voice>1</voice>","<voice>3</voice>",1);
            let a=snapshot(&sample.master_xml);
            let b=snapshot(&xml);
            let matched=|x:Snapshot<'_>,y:Snapshot<'_>|cursor_beams::matched(&[Ok(x),Ok(y),Err("absent".into())]);
            assert_eq!(matched(a.clone(),b.clone())[1].len(),2);
            let rows=inventory([Ok(a.clone()),Ok(b.clone()),Err("absent".into())]);
            assert!(rows.iter().any(|r|r.starts_with("M\tBelegt")&&r.contains("Quellkette")));
            assert!(inspect_surface(&xml).is_err());
            let mut changed=b.clone();
            changed.heads[0].attack+=99;
            assert!(matched(a.clone(),changed)[1].is_empty());
            for wrong in [xml.replace("end</beam>","continue</beam>"),xml.replace("<step>D","<step>G")]{
                assert!(matched(a.clone(),snapshot(&wrong))[1].is_empty());
            }
        }
    }

    #[test]
    fn section_requires_agreeing_signatures_and_unchanged_time(){
        use projection::course::{SectionKey,section_course};
        for shift in [0,31]{
            let sample=crate::beispiel::shifted_input(shift);
            let measure=usize::from(shift)+2;
            let tag=format!("<measure number=\"{measure}\">");
            let xml=sample.master_xml.replace(&tag,&format!("{tag}<attributes><key><fifths>-2</fifths></key></attributes>"));
            let check=|s:&str|section_course(&sample.source,&[],[&snapshot(&sample.master_xml),&snapshot(&xml),&snapshot(s)],
                &[],|_,_|false,SectionKey{measure,opening:0,target:-2});
            check(&xml).unwrap();
            assert!(check(&xml.replace(">-2<",">-1<")).is_err());
            assert!(check(&xml.replace("<step>D","<step>F")).is_err());
            assert!(check(&xml.replacen("end</beam>","continue</beam>",1)).is_err());
        }
    }

    #[test]
    fn grace_at_right_attack_neither_breaks_nor_joins_the_primary_group(){
        let sample=crate::beispiel::shifted_input(39);
        let before="<note><pitch><step>D</step>";
        let grace="<note><grace/><pitch><step>B</step><octave>4</octave></pitch><voice>1</voice><type>eighth</type><staff>1</staff></note>";
        let xml=sample.master_xml.replace(before,&format!("{grace}{before}"));
        let mut score=read(&xml,Map::new()).unwrap();
        assert!(score.links.iter().any(|l|l.kind==LinkKind::Beam(1)&&l.events==[1,3]));
        assert!(score.beam_rests.is_empty());
        score.events[1].grace=Some((4,0));
        assert!(groups::beam_rests(&score.events,score.event(1),score.event(3)).is_none());
        score.events[1].grace=Some((3,0));
        score.events[0].end=score.events[0].at;
        assert!(groups::beam_rests(&score.events,score.event(1),score.event(3)).is_none());
    }
}
