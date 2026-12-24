//! Private clock observation. A candidate has no effect until its exact owner
//! receipt is consumed by a Render commit. No write or release capability.
use super::{ExactEdit, PRINT_EXCHANGES};
use anyhow::{Context, Result, ensure};
use etuschlopf::z1::WrittenAdvance;
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Window {
    bar: u64,
    run: usize,
    unit: i64,
    at: i64,
    end: i64,
}
type Lane = (u8, String);
#[derive(Default)]
struct Slots {
    labelled: usize,
    named: BTreeMap<Window,(Lane,Range<usize>)>,
    rests: BTreeMap<(usize, usize), (Window, Lane)>,
    cursors: BTreeMap<Window, Range<usize>>,
}
fn scalar<'a>(n: Node<'a, '_>, field: &str) -> Result<&'a str> {
    let mut nodes = n.children().filter(|x| x.has_tag_name(field));
    let value = nodes
        .next()
        .and_then(|x| x.text())
        .context("missing cursor field")?;
    ensure!(nodes.next().is_none(), "repeated cursor field");
    Ok(value.trim())
}
impl Slots {
    fn parse(xml: &str) -> Result<Self> {
        let doc = Document::parse(xml)?;
        let mut parts = doc
            .root_element()
            .children()
            .filter(|x| x.has_tag_name("part"));
        let part = parts.next().context("missing part")?;
        ensure!(parts.next().is_none(), "multiple parts");
        let mut slots = Slots::default();
        let mut unit = 0;
        for (i, m) in part
            .children()
            .filter(|x| x.has_tag_name("measure"))
            .enumerate()
        {
            let (mut tick, mut run) = (0i64, 0);
            for n in m.children().filter(Node::is_element) {
                let has = |field| n.children().any(|x| x.has_tag_name(field));
                let kind = n.tag_name().name();
                if kind == "attributes" && has("divisions") {
                    ensure!(tick == 0 && run == 0, "division change within bar");
                    unit = scalar(n, "divisions")?.parse()?;
                }
                if !matches!(kind, "note" | "forward" | "backup")
                    || kind == "note" && (has("chord") || has("grace"))
                {
                    continue;
                }
                let span: i64 = scalar(n, "duration")?.parse()?;
                ensure!(unit > 0 && span > 0, "invalid cursor clock");
                if kind == "backup" {
                    tick = tick
                        .checked_sub(span)
                        .filter(|v| *v >= 0)
                        .context("backup outside measure")?;
                    run += 1;
                    continue;
                }
                let at = tick;
                tick = tick.checked_add(span).context("duration overflow")?;
                let key = Window {
                    bar: i as u64 + 1,
                    run,
                    unit,
                    at,
                    end: tick,
                };
                let r = n.range();
                if kind == "forward" && (has("voice") || has("staff")) {
                    // A labelled cut has a different writer. It cannot consume a
                    // retirement and cannot participate in the neutral clock.
                    ensure!(
                        matches!(scalar(n, "staff")?, "1" | "2")
                            && !scalar(n, "voice")?.is_empty()
                            && n.attributes().len() == 0
                            && n.children().filter(Node::is_element).all(|c| matches!(
                                c.tag_name().name(),
                                "duration" | "staff" | "voice"
                            )),
                        "invalid labelled cut"
                    );
                    let lane=(scalar(n,"staff")?.parse()?,scalar(n,"voice")?.to_owned());
                    ensure!(slots.named.insert(key,(lane,r)).is_none(),"repeated alignment");
                    slots.labelled += 1;
                    continue;
                }
                if kind == "forward" {
                    ensure!(
                        n.attributes().len() == 0
                            && n.children()
                                .filter(Node::is_element)
                                .all(|c| c.has_tag_name("duration")),
                        "not a neutral cursor"
                    );
                    ensure!(slots.cursors.insert(key, r).is_none(), "duplicate advance");
                } else if has("rest")
                    && !has("pitch")
                    && n.attribute("print-object").unwrap_or("yes") == "yes"
                {
                    let lane = (scalar(n, "staff")?.parse()?, scalar(n, "voice")?.to_owned());
                    ensure!(
                        matches!(lane.0, 1 | 2) && !lane.1.is_empty(),
                        "unidentified rest"
                    );
                    slots.rests.insert((r.start, r.end), (key, lane));
                }
            }
        }
        Ok(slots)
    }
    // An exchange can coalesce a sequence of adjacent, separately
    // written rests. Reject gaps, overlapping values and partial coverage.
    fn covered(&self, window: Window, lane: &Lane) -> bool {
        let mut spans = self
            .rests
            .values()
            .filter_map(|(w, l)| {
                (l == lane
                    && (w.bar, w.run, w.unit) == (window.bar, window.run, window.unit)
                    && w.at < window.end
                    && window.at < w.end)
                    .then_some((w.at, w.end))
            })
            .collect::<Vec<_>>();
        spans.sort_unstable();
        let mut next = window.at;
        for (start, end) in spans {
            if start != next || end <= start {
                return false;
            }
            next = end;
        }
        next == window.end && next > window.at
    }
    fn cursor(&self, r: Range<usize>) -> Result<Window> {
        self.cursors
            .iter()
            .find_map(|(&k, b)| (b == &r).then_some(k))
            .context("edit is not one whole neutral forward")
    }
    fn check(&self, live: &BTreeMap<Window, Lane>) -> Result<()> {
        ensure!(
            self.cursors.keys().eq(live.keys()),
            "cursor set changed outside the two owners"
        );
        Ok(())
    }
}
fn core(xml: &str, r: Range<usize>) -> Result<Range<usize>> {
    let s = xml.get(r.clone()).context("invalid edit range")?;
    let trimmed = s.trim();
    ensure!(!trimmed.is_empty(), "empty rest edit");
    let start = r.start + s.len() - s.trim_start().len();
    Ok(start..start + trimmed.len())
}

#[derive(Default)]
struct Journal {
    live: BTreeMap<Window, Lane>,
    owners: BTreeSet<u64>,
    retired: usize,
    restored: usize,
    head: Option<String>,
}
impl Journal {
    fn edit(&mut self, pre: &str, post: &str, edits: &[ExactEdit], retire: bool) -> Result<()> {
        self.observe(pre, post, edits, retire, |_,_,_,_| {})
    }
    fn observe(&mut self, pre: &str, post: &str, edits: &[ExactEdit], retire: bool,
        mut record: impl FnMut(Range<usize>, Range<usize>, Window, &Lane)) -> Result<()> {
        let a = Slots::parse(pre)?;
        let b = Slots::parse(post)?;
        a.check(&self.live)?;
        let (mut left, mut right) = (0, 0usize);
        for e in edits {
            let stable = pre
                .get(left..e.start)
                .context("overlap in exchange script")?;
            let start = right.checked_add(stable.len()).context("offset overflow")?;
            let end = start
                .checked_add(e.replacement.len())
                .context("length overflow")?;
            ensure!(
                post.get(right..start) == Some(stable)
                    && post.get(start..end) == Some(&e.replacement),
                "unexplained exchange"
            );
            let before = core(pre, e.start..e.end)?;
            let after = core(post, start..end)?;
            if retire {
                let (w, lane) = a
                    .rests
                    .get(&(before.start, before.end))
                    .context("no original visible rest")?;
                ensure!(
                    b.cursor(after.clone()).ok() == Some(*w) && self.live.insert(*w, lane.clone()).is_none(),
                    "retirement changed the clock: Takt {}, System {}, Stimme {}, Element rest, Start {}, Dauer {}",
                    w.bar, lane.0, lane.1, w.at, w.end-w.at
                );
                record(before, after, *w, lane);
                self.retired += 1;
            } else {
                let w = a.cursor(before)?;
                let lane = self.live.remove(&w).context("restored unknown advance")?;
                let (mut offset, mut tick) = (after.start, w.at);
                for (&(s, t), (part, id)) in b.rests.range((after.start, 0)..(after.end, 0)) {
                    ensure!(
                        t <= after.end
                            && post.get(offset..s).is_some_and(|gap| gap.trim().is_empty())
                            && (part.bar, part.run, part.unit, part.at)
                                == (w.bar, w.run, w.unit, tick)
                            && id == &lane,
                        "changed restored lane or interval"
                    );
                    offset = t;
                    tick = part.end;
                }
                ensure!(
                    offset == after.end && tick == w.end,
                    "incomplete restored interval"
                );
                self.restored += 1;
            }
            left = e.end;
            right = end;
        }
        ensure!(
            pre.get(left..) == post.get(right..),
            "exchange suffix changed"
        );
        b.check(&self.live)
    }
    fn drain(&mut self, final_step: bool) -> Result<()> {
        let changes = PRINT_EXCHANGES
            .with(|queue| {
                let mut current = queue.borrow_mut();
                if final_step {
                    current.take()
                } else {
                    current.replace(Vec::new())
                }
            })
            .context("missing commit sequence")?;
        for entry in changes {
            let e = entry?;
            ensure!(self.owners.insert(e.id), "reused receipt");
            self.edit(&e.pre, &e.post, &e.edits, e.retire)?;
            self.head = None;
        }
        Ok(())
    }
    fn checkpoint(&mut self, source: &str) -> Result<()> {
        if self.retired > 0 {
            Slots::parse(source)?.check(&self.live)?;
            self.head = Some(crate::sha256::hex(source.as_bytes()));
        } else {
            ensure!(
                !source.contains("<forward"),
                "advance predates rest exchange"
            );
        }
        Ok(())
    }
    fn finish(
        &self,
        origin: &str,
        master: &str,
        print: &str,
    ) -> Result<(Vec<WrittenAdvance>, usize, usize)> {
        ensure!(
            !self.live.is_empty() && self.retired == self.restored + self.live.len(),
            "no surviving exchange"
        );
        ensure!(
            self.head.as_ref() == Some(&crate::sha256::hex(print.as_bytes())),
            "stale print course"
        );
        for (stage, xml) in [("origin", origin), ("master", master)] {
            let frame = Slots::parse(xml)?;
            ensure!(
                frame.cursors.is_empty() && frame.labelled == 0,
                "separate print clock has advances in {stage}"
            );
            let rests = frame.rests.values().collect::<Vec<_>>();
            for (window, lane) in &self.live {
                ensure!(
                    rests
                        .iter()
                        .filter(|(k, v)| k == window && v == lane)
                        .count()
                        == 1,
                    "{stage} lacks original rest at {window:?} {lane:?}"
                );
            }
        }
        let current = Slots::parse(print)?;
        ensure!(current.labelled == 0, "separate labelled cuts in print");
        current.check(&self.live)?;
        let mut proof = current
            .cursors
            .into_iter()
            .map(|(w, bytes)| {
                let (staff, voice) = self.live[&w].clone();
                WrittenAdvance {
                    bytes,
                    bar: w.bar,
                    at: w.at,
                    end: w.end,
                    unit: w.unit,
                    staff,
                    voice,
                }
            })
            .collect::<Vec<_>>();
        proof.sort_by_key(|r| r.bytes.start);
        Ok((proof, self.retired, self.restored))
    }
}

// One synchronous project on the owning thread. Failure is sticky. A new
// project, an aborted run and the early decision cannot share evidence.
thread_local! {static ACTIVE:std::cell::RefCell<Option<Result<Journal>>>=const{std::cell::RefCell::new(None)};}
pub(crate) fn begin() {
    PRINT_EXCHANGES.with(|queue| *queue.borrow_mut() = Some(Vec::new()));
    ACTIVE.with(|a| *a.borrow_mut() = Some(Ok(Journal::default())));
}
fn visit(f: impl FnOnce(&mut Journal) -> Result<()>) {
    ACTIVE.with(|a| {
        let mut current = a.borrow_mut();
        if let Some(Ok(book)) = current.as_mut()
            && let Err(e) = f(book)
        {
            *current = Some(Err(e));
            PRINT_EXCHANGES.with(|queue| {
                queue.borrow_mut().take();
            });
        }
    });
}
pub(crate) fn checkpoint(source: &str) {
    visit(|book| {
        book.drain(false)?;
        book.checkpoint(source)
    });
}
// A mixed course can only be obtained from a completed, hash-bound
// journal. Its neutral passages do not attest the master alignments.
pub(crate) struct Mixed {
    source:String,
    live:BTreeMap<Window,Lane>,
}

// Observe only the selected final commit. Unwinding or an early return must
// never leave a receipt available to the next job on this worker.
pub(crate) struct LateScope;
impl Drop for LateScope {
    fn drop(&mut self) {
        PRINT_EXCHANGES.with(|slot| slot.borrow_mut().take());
    }
}
impl LateScope {
    pub(crate) fn start() -> Result<Self> {
        PRINT_EXCHANGES.with(|slot| {
            let mut queue = slot.borrow_mut();
            ensure!(queue.is_none(), "active print journal");
            *queue = Some(Vec::new());
            Ok(Self)
        })
    }

    pub(crate) fn finish(self, history: &Mixed, before: &str, log: &mut String)
        -> Result<Vec<etuschlopf::satz_druck::zulassung::RestBatch>> {
        let changes = PRINT_EXCHANGES.with(|slot| slot.borrow_mut().take()).context("missing late journal")?;
        let mut batches = Vec::new();
        if changes.is_empty() { return Ok(batches); }
        ensure!(history.source == crate::sha256::hex(before.as_bytes()), "foreign late source");
        let mut book = Journal { live: history.live.clone(), ..Default::default() };
        for entry in changes {
            let e = entry?;
            ensure!(e.retire && book.owners.insert(e.id) && !e.edits.is_empty(), "invalid late receipt");
            let mut spans = Vec::new();
            book.observe(&e.pre, &e.post, &e.edits, true, |old,new,w,(staff,voice)| {
                spans.push((old,new));
                log.push_str(&format!("MixedRestReceipt: id={} Takt {}, System {staff}, Stimme {voice}, Element rest, Lauf {}, divisions {}, Start {}, Dauer {}\n",
                    e.id, w.bar, w.run, w.unit, w.at, w.end-w.at));
            })?;
            batches.push(etuschlopf::satz_druck::zulassung::RestBatch { pre:e.pre, post:e.post, spans });
        }
        Ok(batches)
    }
}

impl Mixed {
    pub(crate) fn verify(&self, origin:&str, master:&str, print:&str,
        cuts:&[WrittenAdvance])->Result<Vec<WrittenAdvance>>{
        ensure!(self.source==crate::sha256::hex(print.as_bytes()) && !self.live.is_empty(),
            "foreign print history");
        let o=Slots::parse(origin)?;
        let m=Slots::parse(master)?;
        let p=Slots::parse(print)?;
        p.check(&self.live)?;
        ensure!(o.cursors.is_empty() && o.named.is_empty() && m.cursors.is_empty()
            && !cuts.is_empty() && m.named.len()==cuts.len(),"mixed source population");
        let mut pending=m.named.clone();
        let mut joined=BTreeSet::new();
        let mut rows=Vec::new();
        for x in cuts{
            let (&w,(lane,_))=m.named.iter().find(|(_,(_,r))|*r==x.bytes)
                .context("unbound master alignment")?;
            ensure!((w.bar,w.at,w.end,w.unit,lane.0,&lane.1)==(x.bar,x.at,x.end,x.unit,x.staff,&x.voice)
                && pending.remove(&w).is_some(),"changed master alignment");
            if let Some((id,r))=p.named.get(&w){
                ensure!(id==lane && master[x.bytes.clone()]==print[r.clone()],"different labelled cut");
                let mut row=x.clone(); row.bytes=r.clone(); rows.push(row);
            }else{
                // A writer may retire the original rest as a single unit
                // while the master retains a rest followed by a named cut.
                let mut candidates=self.live.iter().filter(|(full,id)| {
                    *id==lane && full.at<=w.at && (full.end==w.end ||
                        (full.at<w.at && w.end<full.end))
                        && Window{at:w.at,end:w.end,..**full}==w
                });
                let (&full,_)=candidates.next().context("missing print alignment")?;
                ensure!(candidates.next().is_none() && joined.insert(full)
                    && o.covered(full,lane), "ambiguous or foreign print alignment");
                if w.end<full.end {
                    ensure!(m.covered(Window{at:w.end,..full},lane),
                        "missing measured suffix after master alignment");
                }
                if full.at<w.at {
                    ensure!(m.covered(Window{end:w.at,..full},lane),
                        "missing measured prefix before master alignment");
                }
            }
        }
        ensure!(pending.is_empty() && p.named.len()==rows.len(),"surplus print alignment");
        for (w,bytes) in p.cursors{
            let lane=&self.live[&w];
            ensure!(m.covered(w,lane) || o.covered(w,lane),"uncovered neutral exchange {w:?} {lane:?}");
            rows.push(WrittenAdvance{bytes,bar:w.bar,at:w.at,end:w.end,unit:w.unit,staff:lane.0,voice:lane.1.clone()});
        }
        rows.sort_by_key(|r|r.bytes.start);
        Ok(rows)
    }
}

type History = Result<(Vec<WrittenAdvance>, usize, usize)>;
pub(crate) fn finish_observed(
    origin: &str,
    master: &str,
    print: Option<&str>,
) -> (History, Vec<WrittenAdvance>, Option<Mixed>) {
    visit(|book| book.drain(true));
    PRINT_EXCHANGES.with(|queue| {
        queue.borrow_mut().take();
    });
    let mut local = Vec::new();
    let mut mixed=None;
    let history = (|| -> History {
        let book = ACTIVE
            .with(|a| a.borrow_mut().take())
            .context("no active render project")??;
        let print = print.context("no separate print course")?;
        // Independent local inventory only. No authority for a master clock.
        if book.retired == book.live.len() + book.restored
            && book.head.as_ref() == Some(&crate::sha256::hex(print.as_bytes()))
            && let (Ok(before), Ok(after)) = (Slots::parse(origin), Slots::parse(print))
            && before.cursors.is_empty()
            && before.labelled == 0
            && after.check(&book.live).is_ok()
        {
            if !book.live.is_empty() {
                mixed=Some(Mixed{source:crate::sha256::hex(print.as_bytes()),live:book.live.clone()});
            }
            let middle = Slots::parse(master).ok();
            for (w, bytes) in after.cursors {
                let lane = &book.live[&w];
                if before.covered(w, lane) || middle.as_ref().is_some_and(|s| s.covered(w, lane)) {
                    local.push(WrittenAdvance {
                        bytes,
                        bar: w.bar,
                        at: w.at,
                        end: w.end,
                        unit: w.unit,
                        staff: lane.0,
                        voice: lane.1.clone(),
                    });
                }
            }
        }
        book.finish(origin, master, print)
    })();
    (history, local, mixed)
}

#[cfg(test)]
mod tests {
    use super::*;
    const STEP: &str = "<forward><duration>4</duration></forward>";
    fn rest(lane: &str, len: usize) -> String {
        format!(
            "<note><rest/><duration>{len}</duration><voice>{lane}</voice><staff>2</staff></note>"
        )
    }
    fn score(a: &str, b: &str) -> String {
        format!(
            "<score-partwise><part><measure><attributes><divisions>4</divisions></attributes>{a}<backup><duration>4</duration></backup>{b}</measure></part></score-partwise>"
        )
    }
    fn change(pre: &str, old: &str, new: &str, last: bool) -> ExactEdit {
        let start = if last { pre.rfind(old) } else { pre.find(old) }.unwrap();
        ExactEdit {
            start,
            end: start + old.len(),
            replacement: new.to_string(),
        }
    }
    #[test]
    fn late_scope_is_exclusive_and_discards_aborted_receipts() -> Result<()> {
        let scope = LateScope::start()?;
        assert!(LateScope::start().is_err());
        PRINT_EXCHANGES.with(|q| q.borrow_mut().as_mut().unwrap().push(Err(anyhow::anyhow!("aborted"))));
        drop(scope);
        let empty = Mixed {source:String::new(), live:BTreeMap::new()};
        assert!(LateScope::start()?.finish(&empty,"",&mut String::new())?.is_empty());
        Ok(())
    }

    #[test]
    fn consumed_late_rest_must_preserve_existing_run_and_clock() -> Result<()> {
        let old = rest("alto",4);
        let pre = score(STEP,&old);
        let history = Mixed {source:crate::sha256::hex(pre.as_bytes()),
            live:Slots::parse(&pre)?.cursors.keys().map(|w|(*w,(1,"top".into()))).collect()};
        for (next,count,retire,ok) in [(STEP,1,true,true),(STEP,2,true,false),
            (STEP,1,false,false),("<forward><duration>3</duration></forward>",1,true,false)] {
            let scope = LateScope::start()?;
            for _ in 0..count {
                let event = super::super::CommittedPrintExchange { id:9, pre:pre.clone().into(),
                    post:score(STEP,next), edits:vec![change(&pre,&old,next,false)].into(), retire };
                PRINT_EXCHANGES.with(|q| q.borrow_mut().as_mut().unwrap().push(Ok(event)));
            }
            let mut log = String::new();
            let result = scope.finish(&history,&pre,&mut log);
            assert_eq!(result.is_ok(),ok);
            if ok {
                assert_eq!(result?[0].spans.len(),1);
                assert!(log.contains("Stimme alto"));
            }
        }
        Ok(())
    }
    fn pair() -> Result<(String, String, Journal)> {
        let (a, b) = (rest("alto", 4), rest("tenor", 4));
        let origin = score(&a, &b);
        let print = score(STEP, STEP);
        let mut j = Journal::default();
        j.edit(
            &origin,
            &print,
            &[
                change(&origin, &a, STEP, false),
                change(&origin, &b, STEP, false),
            ],
            true,
        )?;
        Ok((origin, print, j))
    }
    #[test]
    fn neutral_whole_needs_measured_prefix_and_exact_named_tail() -> Result<()> {
        let a=rest("alto",4);
        let b=rest("tenor",4);
        let origin=score(&a,&b);
        let label="<forward><duration>1</duration><voice>alto</voice><staff>2</staff></forward>";
        let print=score(STEP,&b);
        let mut j=Journal::default();
        j.edit(&origin,&print,&[change(&origin,&a,STEP,false)],true)?;
        let mixed=Mixed{source:crate::sha256::hex(print.as_bytes()),live:j.live};
        let check=|lane:&str, len:usize, old:&str| {
            let master=score(&(rest(lane,len)+label),&b);
            let start=master.find(label).unwrap();
            let at=len as i64;
            let cuts=[WrittenAdvance{bytes:start..start+label.len(),bar:1,staff:2,unit:4,
                at,end:at+1,voice:"alto".into()}];
            mixed.verify(old,&master,&print,&cuts)
        };
        let rows=check("alto",3,&origin)?;
        assert_eq!(rows.len(),1);
        assert_eq!((rows[0].at,rows[0].end),(0,4));
        assert!(check("alto",2,&origin).is_err());
        assert!(check("tenor",3,&origin).is_err());
        assert!(check("alto",3,&score(&b,&a)).is_err());
        Ok(())
    }

    #[test]
    fn mixed_clock_is_bound_to_both_documents_and_runs() -> Result<()> {
        let label="<forward><duration>4</duration><voice>alto</voice><staff>2</staff></forward>";
        let a=rest("alto",4);
        let b=rest("tenor",4);
        let origin=score(&a,&b);
        let master=score(label,&b);
        let print=score(label,STEP);
        let mut j=Journal::default();
        j.edit(&master,&print,&[change(&master,&b,STEP,true)],true)?;
        let mixed=Mixed{source:crate::sha256::hex(print.as_bytes()),live:j.live};
        let start=master.find(label).unwrap();
        let mut cuts=[WrittenAdvance{bytes:start..start+label.len(),bar:1,staff:2,unit:4,at:0,end:4,voice:"alto".into()}];
        let verified=mixed.verify(&origin,&master,&print,&cuts)?;
        assert_eq!(verified.len(),2);
        assert_eq!(verified[1].voice,"tenor");
        assert!(mixed.verify(&origin,&master,&score(STEP,label),&cuts).is_err());
        assert!(mixed.verify(&origin,&master,&print,&[]).is_err());
        cuts[0].end-=1;
        assert!(mixed.verify(&origin,&master,&print,&cuts).is_err());
        Ok(())
    }
    #[test]
    fn separate_runs_and_restore_to_subdivided_rest() -> Result<()> {
        let (origin, print, mut j) = pair()?;
        let parts = rest("tenor", 1) + &rest("tenor", 3);
        let new = score(STEP, &parts);
        j.edit(&print, &new, &[change(&print, STEP, &parts, true)], false)?;
        j.checkpoint(&new)?;
        let (rows, retired, restored) = j.finish(&origin, &origin, &new)?;
        assert_eq!((retired, restored, rows.len()), (2, 1, 1));
        assert_eq!(rows[0].voice, "alto");
        assert_eq!(&new[rows[0].bytes.clone()], STEP);
        Ok(())
    }
    #[test]
    fn partial_restoration_or_wrong_voice_cannot_consume_a_cursor() -> Result<()> {
        for bad in [
            rest("alto", 4),
            rest("tenor", 3),
            rest("tenor", 5),
            rest("tenor", 2) + &rest("alto", 2),
        ] {
            let (_, print, mut j) = pair()?;
            assert!(
                j.edit(
                    &print,
                    &score(STEP, &bad),
                    &[change(&print, STEP, &bad, true)],
                    false
                )
                .is_err()
            );
        }
        Ok(())
    }
    #[test]
    fn exact_partition_cannot_borrow_time_from_a_neighbour() -> Result<()> {
        let w = Window {
            bar: 1,
            run: 0,
            unit: 4,
            at: 0,
            end: 4,
        };
        let check = |a, b, v| -> Result<bool> {
            let xml = score(&(rest("alto", a) + &rest(v, b)), STEP).replace("<backup><duration>4</duration></backup>","");
            Ok(Slots::parse(&xml)?.covered(w, &(2, "alto".into())))
        };
        assert!(check(3, 1, "alto")?);
        assert!(!check(3, 2, "alto")?);
        assert!(!check(2, 1, "alto")?);
        assert!(!check(3, 1, "tenor")?);
        Ok(())
    }
    #[test]
    fn mixed_cuts_do_not_authorize_a_neutral_clock() -> Result<()> {
        let (origin, print, mut j) = pair()?;
        let mixed = print.replace(
            "</measure>",
            "<forward><duration>1</duration><voice>2</voice><staff>2</staff></forward></measure>",
        );
        j.checkpoint(&mixed)?;
        assert_eq!(Slots::parse(&mixed)?.labelled, 1);
        assert!(j.finish(&origin, &origin, &mixed).is_err());
        Ok(())
    }
    #[test]
    fn lineage_and_last_actual_print_are_required() -> Result<()> {
        let (origin, print, mut j) = pair()?;
        assert!(j.checkpoint(&origin).is_err());
        let (_, _, mut j) = pair()?;
        j.checkpoint(&print)?;
        assert!(j.finish(&origin, &origin, &(print.clone() + " ")).is_err());
        let (_, _, mut j) = pair()?;
        j.checkpoint(&print)?;
        assert!(
            j.finish(&origin, &origin.replace("alto", "tenor"), &print)
                .is_err()
        );
        let (origin, print, mut j) = pair()?;
        j.checkpoint(&print)?;
        assert!(j.finish(&print, &origin, &print).is_err());
        Ok(())
    }
}
