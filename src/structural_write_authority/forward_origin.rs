//! Only a cut made by the actual writer can classify a displaced rest.
//! The metrical and head checks below can reject that decision, never infer it.
use crate::master_state_identity::ExactTransformationReceipt;
use anyhow::{Context, Result, ensure};
use etuschlopf::z1::Snapshot;
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

type Key = (usize, usize);
fn key(r: &Range<usize>) -> Key {
    (r.start, r.end)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    Back,
    Advance,
    Rest,
    Tone {
        midi: i64,
        anchor: usize,
        ties: Vec<String>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Step {
    bar: usize,
    segment: usize,
    unit: i64,
    at: i64,
    end: i64,
    staff: String,
    voice: String,
    shown: bool,
    kind: Kind,
}
struct Tape {
    steps: Vec<Step>,
    spans: Vec<Range<usize>>,
    index: BTreeMap<Key, usize>,
}
fn field<'a>(n: Node<'a, '_>, tag: &str) -> Result<Option<&'a str>> {
    let mut children = n.children().filter(|x| x.has_tag_name(tag));
    let value = children
        .next()
        .map(|x| x.text().context("missing cursor scalar"))
        .transpose()?;
    ensure!(children.next().is_none(), "duplicate cursor field {tag}");
    Ok(value.map(str::trim))
}
fn midi(p: Node<'_, '_>) -> Result<i64> {
    let pc = match field(p, "step")? {
        Some("C") => 0,
        Some("D") => 2,
        Some("E") => 4,
        Some("F") => 5,
        Some("G") => 7,
        Some("A") => 9,
        Some("B") => 11,
        _ => anyhow::bail!("pitch step"),
    };
    let oct = field(p, "octave")?.context("pitch octave")?.parse::<i8>()?;
    let alt = field(p, "alter")?.unwrap_or("0").parse::<i8>()?;
    let pitch = (i64::from(oct) + 1) * 12 + pc + i64::from(alt);
    ensure!((0..=127).contains(&pitch), "pitch out of range");
    Ok(pitch)
}

impl Tape {
    fn parse(xml: &str) -> Result<Self> {
        let doc = Document::parse(xml)?;
        let mut parts = doc
            .root_element()
            .children()
            .filter(|x| x.has_tag_name("part"));
        let part = parts.next().context("missing part")?;
        ensure!(parts.next().is_none(), "multiple cursor domains");
        let (mut steps, mut spans, mut index) = (Vec::<Step>::new(), Vec::new(), BTreeMap::new());
        let mut unit = 0i64;
        for (i, bar) in part
            .children()
            .filter(|x| x.has_tag_name("measure"))
            .enumerate()
        {
            let (mut cursor, mut segment, mut anchor) = (0i64, 0, None::<usize>);
            let first = steps.len();
            for n in bar.children().filter(Node::is_element) {
                let tag = n.tag_name().name();
                if tag == "attributes"
                    && let Some(s) = field(n, "divisions")?
                {
                    ensure!(first == steps.len(), "mid-measure divisions");
                    unit = s.parse()?;
                }
                if !matches!(tag, "note" | "forward" | "backup") {
                    continue;
                }
                let has = |name| n.children().any(|c| c.has_tag_name(name));
                ensure!(unit > 0, "divisions missing");
                let grace = tag == "note" && has("grace");
                let dur = field(n, "duration")?.map(str::parse::<i64>).transpose()?;
                ensure!(
                    if grace {
                        dur.is_none()
                    } else {
                        dur.is_some_and(|d| d > 0)
                    },
                    "invalid written duration"
                );
                let dur = dur.unwrap_or(0);
                let mut at = cursor;
                let kind = match tag {
                    "backup" => {
                        at = cursor
                            .checked_sub(dur)
                            .filter(|v| *v >= 0)
                            .context("backup before measure")?;
                        segment += 1;
                        Kind::Back
                    }
                    "forward" => Kind::Advance,
                    _ if has("rest") => {
                        ensure!(!has("chord") && !has("pitch") && !grace, "non-atomic rest");
                        Kind::Rest
                    }
                    _ => {
                        let head = if has("chord") {
                            let host = anchor.context("unbound chord")?;
                            at = steps[host].at;
                            host
                        } else {
                            steps.len()
                        };
                        let pitch = n
                            .children()
                            .find(|c| c.has_tag_name("pitch"))
                            .context("unpitched carrier")?;
                        let ties = n
                            .children()
                            .filter(|c| c.has_tag_name("tie"))
                            .map(|c| c.attribute("type").unwrap_or("").to_string())
                            .collect();
                        Kind::Tone {
                            midi: midi(pitch)?,
                            anchor: head,
                            ties,
                        }
                    }
                };
                let end = at.checked_add(dur).context("cursor overflow")?;
                if !has("chord") {
                    anchor = matches!(kind, Kind::Tone { .. }).then_some(steps.len());
                    cursor = if kind == Kind::Back { at } else { end };
                }
                ensure!(
                    index.insert(key(&n.range()), steps.len()).is_none(),
                    "repeated cursor span"
                );
                spans.push(n.range());
                steps.push(Step {
                    bar: i + 1,
                    unit,
                    segment,
                    at,
                    end,
                    kind,
                    staff: field(n, "staff")?.unwrap_or("").to_owned(),
                    voice: field(n, "voice")?.unwrap_or("").to_owned(),
                    shown: n.attribute("print-object").unwrap_or("yes") == "yes",
                });
            }
        }
        Ok(Self {
            steps,
            spans,
            index,
        })
    }
    fn locate(&self, range: &Range<usize>) -> Result<usize> {
        self.index
            .get(&key(range))
            .copied()
            .context("foreign cursor range")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Cut {
    origin: Key,
    parent: (i64, i64),
    part: usize,
    slot: usize,
    emitted: Key,
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Book {
    before: String,
    after: String,
    steps: Vec<Step>,
    heads: BTreeMap<usize, usize>,
    cuts: Vec<Cut>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Hit {
    slot: usize,
    source: u64,
    attack: u64,
    fragment: u64,
    part: usize,
    from: i64,
    to: i64,
    voice: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Checked {
    cuts: Vec<Cut>,
    slices: Vec<Vec<Hit>>,
    voices: Vec<String>,
}

fn overlap(a: &Step, b: &Step) -> Option<(i64, i64)> {
    let x = a.at.max(b.at);
    let y = a.end.min(b.end);
    (a.bar == b.bar && a.unit == b.unit && a.staff == b.staff && x < y).then_some((x, y))
}

#[derive(Default)]
struct Emissions {
    parts: Vec<(Range<usize>, bool, usize)>,
    source: Option<usize>,
}
type Rows = BTreeMap<Key, Emissions>;

// On rejection, count exact one-for-one, unlabelled substitutions at this
// writer only. A later population can have a different size. Never restore
// an identity from these observations or issue a partial Book.
fn rejected_partition(old: &Tape, new: &Tape, rows: &Rows, xml: &str) -> String {
    let advances = |t: &Tape| t.steps.iter().filter(|s|s.kind == Kind::Advance).count();
    let mut unlabelled = BTreeSet::new();
    let mut emitted = 0_usize;
    for (&(a,b), row) in rows {
        emitted += row.parts.iter().filter(|(_, cut, _)|*cut).count();
        let [(range,true,0)] = row.parts.as_slice() else {continue};
        let (Ok(i),Ok(j)) = (old.locate(&(a..b)),new.locate(range)) else {continue};
        let (p,q) = (&old.steps[i], &new.steps[j]);
        if row.source.is_none() && p.kind == Kind::Rest && q.kind == Kind::Advance
            && p.shown && q.shown && !p.staff.is_empty() && !p.voice.is_empty()
            && q.staff.is_empty() && q.voice.is_empty()
            && (p.bar,p.segment,p.unit,p.at,p.end) == (q.bar,q.segment,q.unit,q.at,q.end)
        {
            unlabelled.insert(j);
        }
    }
    format!("rest partition drift incoming={} emitted={} same_span_unlabelled={} outgoing={} writer_sha256={}",
        advances(old), emitted, unlabelled.len(), advances(new),crate::sha256::hex(xml.as_bytes()))
}
impl Book {
    pub(super) fn projected(
        before: &str,
        projection: &super::FinalChordProjectionResult,
        bound: &super::CanonicalBoundFinalChordEncodingPlan,
    ) -> Result<Self> {
        let mut rows = Rows::new();
        for r in &projection.non_pitched_continuations {
            let origins = (r.source_note_start, r.source_note_end);
            rows.entry(origins).or_default().parts.push((
                r.projected_start..r.projected_end,
                r.carrier == super::FinalChordNonPitchedCarrier::Forward,
                r.fragment_ordinal,
            ));
        }
        let bindings = bound
            .input_bindings
            .iter()
            .map(|b| ((b.source_note_start, b.source_note_end), b.source_event_id))
            .collect::<BTreeMap<_, _>>();
        for r in &projection.provenance {
            let k = (r.source_note_start, r.source_note_end);
            let id = *bindings.get(&k).context("missing original print head")?;
            let row = rows.entry(k).or_default();
            ensure!(
                row.source.replace(id).is_none_or(|old| old == id),
                "conflicting print identities"
            );
            row.parts.push((
                r.projected_note_start..r.projected_note_end,
                false,
                r.fragment_ordinal,
            ));
        }
        for r in rows.values_mut() {
            r.parts.sort_by_key(|p| p.0.start);
        }
        Self::collect_rows(before, &projection.xml, &rows,true)
    }

    pub(crate) fn capture(
        receipt: Option<&ExactTransformationReceipt>,
        before: &str,
        after: &str,
    ) -> Result<Self> {
        let receipt = receipt.context("no writer receipt")?;
        let capture = receipt
            .final_chord_capture()
            .context("missing emission course")?
            .as_ref()
            .map_err(|why| anyhow::anyhow!("{why}"))?;
        ensure!(
            capture.validate_execution(receipt, before)? == after,
            "wrong projection endpoint"
        );
        let mut rows = Rows::new();
        for row in capture.rows() {
            ensure!(
                row.outputs().len() == row.emission_ordinals().len(),
                "emission count"
            );
            let parts = row
                .outputs()
                .iter()
                .zip(row.emission_ordinals())
                .map(|((r, f), n)| (r.clone(), *f, *n))
                .collect();
            ensure!(
                rows.insert(
                    key(row.input()),
                    Emissions {
                        source: row.source(),
                        parts
                    }
                )
                .is_none(),
                "repeated source"
            );
        }
        Self::from_rows(before, after, &rows)
    }

    fn from_rows(before: &str, after: &str, rows: &Rows) -> Result<Self> {
        Self::collect_rows(before,after,rows,false)
    }

    fn collect_rows(before:&str,after:&str,rows:&Rows,allow_inherited:bool)->Result<Self>{
        let old = Tape::parse(before)?;
        let new = Tape::parse(after)?;
        let mut cuts = Vec::new();
        let mut heads = BTreeMap::new();
        let mut consumed = BTreeSet::new();
        let mut emitted = BTreeSet::new();
        for (&origin, row) in rows {
            let id = old.locate(&(origin.0..origin.1))?;
            ensure!(consumed.insert(id), "duplicate writer input");
            let parent = &old.steps[id];
            let has_cut = row.parts.iter().any(|(_, f, _)| *f);
            if has_cut {
                ensure!(
                    row.source.is_none()
                        && parent.kind == Kind::Rest
                        && parent.shown
                        && !parent.staff.is_empty()
                        && !parent.voice.is_empty(),
                    "unowned rest span"
                );
            }
            let mut cursor = parent.at;
            for (part, (range, is_cut, ordinal)) in row.parts.iter().enumerate() {
                let slot = new.locate(range)?;
                let item = &new.steps[slot];
                ensure!(
                    emitted.insert(slot) && *ordinal == part,
                    "repeated or shuffled emission"
                );
                if has_cut {
                    ensure!(
                        item.bar == parent.bar
                            && item.unit == parent.unit
                            && item.staff == parent.staff
                            && item.voice == parent.voice
                            && item.shown
                            && item.at == cursor
                            && item.end <= parent.end
                            && item.at < item.end
                            && item.kind == if *is_cut { Kind::Advance } else { Kind::Rest },
                        "{}", rejected_partition(&old,&new,rows,after)
                    );
                    cursor = item.end;
                    if *is_cut {
                        cuts.push(Cut {
                            origin,
                            parent: (parent.at, parent.end),
                            part,
                            slot,
                            emitted: key(range),
                        });
                    }
                } else if let Some(id) = row.source {
                    ensure!(
                        matches!(item.kind, Kind::Tone { .. }) && heads.insert(slot, id).is_none(),
                        "head drift"
                    );
                }
            }
            ensure!(!has_cut || cursor == parent.end, "rest not exhausted");
        }
        cuts.sort_by_key(|v| v.slot);
        let neutral=|s:&Step|s.kind==Kind::Advance && s.voice.is_empty() && s.staff.is_empty();
        if allow_inherited{
            ensure!(old.steps.iter().filter(|s|neutral(s)).eq(new.steps.iter().filter(|s|neutral(s))),
                "untracked neutral clock changed during projection");
        }
        ensure!(
            new.steps
                .iter()
                .enumerate()
                .filter(|(_, s)| s.kind == Kind::Advance && !(allow_inherited && neutral(s)))
                .map(|(i, _)| i)
                .eq(cuts.iter().map(|cut| cut.slot)),
            "advance outside rest projections"
        );
        Ok(Self {
            before: crate::sha256::hex(before.as_bytes()),
            after: crate::sha256::hex(after.as_bytes()),
            steps: new.steps,
            heads,
            cuts,
        })
    }

    // A single book can answer only for its own clock. Never expose its
    // unpaired rows to the projector or manufacture a second writer.
    pub(crate) fn master_clock(&self,sources:&[etuschlopf::vertrag::Source],
        original:&Snapshot<'_>,current:&Snapshot<'_>)->Result<etuschlopf::z1::projection::TimeProof>{
        let checked=self.check(current)?;
        let steps=self.attest(current,&checked)?;
        etuschlopf::z1::projection::master_clock(sources,original,current,&steps)
            .map_err(|why|anyhow::anyhow!("{why:?}"))
    }

    pub(crate) fn checked_population(&self, current: &Snapshot<'_>) -> Result<usize> {
        Ok(self.check(current)?.cuts.len())
    }

    pub(crate) fn check(&self, current: &Snapshot<'_>) -> Result<Checked> {
        ensure!(self.steps.iter().filter(|s|s.kind==Kind::Advance).count()==self.cuts.len(),
            "mixed clock requires independent retirement receipts");
        self.check_cuts(current)
    }

    fn check_cuts(&self,current:&Snapshot<'_>)->Result<Checked>{
        let now = Tape::parse(current.xml)?;
        ensure!(
            self.steps.len() == now.steps.len(),
            "cursor sequence changed"
        );
        let mut bound = BTreeMap::new();
        let mut unique = BTreeSet::new();
        for head in &current.heads {
            let pos = now.locate(&head.bytes)?;
            ensure!(
                self.heads.get(&pos).copied() == Some(usize::try_from(head.source)?)
                    && bound.insert(pos, head).is_none()
                    && unique.insert((head.fragment, head.part)),
                "unbound or exchanged source at slot {pos}"
            );
        }
        ensure!(
            bound.len() == self.heads.len(),
            "incomplete source coverage"
        );
        for (i, (a, b)) in self.steps.iter().zip(&now.steps).enumerate() {
            // A voice label may change only on a separately authenticated pitched
            // occurrence. All timing, chord, pitch and tie fields still match.
            if a != b {
                let mut transported = a.clone();
                if bound.contains_key(&i) {
                    transported.voice.clone_from(&b.voice);
                }
                ensure!(&transported == b, "cursor drift at slot {i}");
            }
            ensure!(
                matches!(a.kind, Kind::Tone { .. }) == bound.contains_key(&i),
                "pitch binding count"
            );
        }
        let mut slices = Vec::new();
        for cut in &self.cuts {
            let window = &self.steps[cut.slot];
            let mut hits = Vec::new();
            for (&pos, h) in &bound {
                let tone = &self.steps[pos];
                if !tone.shown || tone.voice != window.voice {
                    continue;
                }
                let Some((from, to)) = overlap(window, tone) else {
                    continue;
                };
                if let Kind::Tone { anchor, .. } = tone.kind {
                    ensure!(
                        bound.contains_key(&anchor) && self.steps[anchor].at == tone.at,
                        "missing chord host"
                    );
                }
                hits.push(Hit {
                    slot: pos,
                    source: h.source,
                    attack: h.attack,
                    fragment: h.fragment,
                    part: h.part,
                    from,
                    to,
                    voice: now.steps[pos].voice.clone(),
                });
            }
            hits.sort_by_key(|h| (h.from, h.to, h.slot));
            let mut upto = window.at;
            for h in &hits {
                ensure!(h.from <= upto && h.from < h.to, "gap in rest coverage");
                upto = upto.max(h.to);
            }
            ensure!(upto == window.end, "incomplete rest coverage");
            slices.push(hits);
        }
        Ok(Checked {
            cuts: self.cuts.clone(),
            slices,
            voices: now.steps.iter().map(|s| s.voice.clone()).collect(),
        })
    }
}

impl Book {
    pub(crate) fn direct_steps(&self, current:&Snapshot<'_>) -> Result<Vec<etuschlopf::z1::WrittenAdvance>> {
        self.attest(current,&self.check(current)?)
    }

    fn attest(
        &self,
        current: &Snapshot<'_>,
        checked: &Checked,
    ) -> Result<Vec<etuschlopf::z1::WrittenAdvance>> {
        ensure!(
            self.check(current)? == *checked,
            "advance or voice changed after preflight"
        );
        self.cut_bytes(current)
    }

    // Only the explicit projections are returned. The strict check above
    // remains mandatory for all beam, clock, scene and authority uses.
    pub(crate) fn inventory_cuts(&self,current:&Snapshot<'_>)->Result<Vec<etuschlopf::z1::WrittenAdvance>>{
        self.check_cuts(current)?;
        self.cut_bytes(current)
    }
    fn cut_bytes(&self,current:&Snapshot<'_>)->Result<Vec<etuschlopf::z1::WrittenAdvance>>{
        let tape = Tape::parse(current.xml)?;
        self.cuts
            .iter()
            .map(|cut| {
                let item = &tape.steps[cut.slot];
                Ok(etuschlopf::z1::WrittenAdvance {
                    bytes: tape.spans[cut.slot].clone(),
                    bar: item.bar as u64,
                    at: item.at,
                    end: item.end,
                    unit: item.unit,
                    staff: item.staff.parse()?,
                    voice: item.voice.clone(),
                })
            })
            .collect()
    }
}
#[derive(Debug)]
pub(crate) struct Pair {
    master: Checked,
    print: Checked,
}

fn same_slices(left: &[Hit], right: &[Hit]) -> bool {
    let identity = |h: &Hit| (h.source, h.attack, h.fragment, h.part, h.from, h.to);
    left.iter().map(identity).eq(right.iter().map(identity))
}

impl Book {
    pub(crate) fn bind(
        &self,
        p: &Book,
        master: &Snapshot<'_>,
        print: &Snapshot<'_>,
    ) -> Result<Pair> {
        let m = self;
        let a = m.check(master)?;
        let b = p.check(print)?;
        ensure!(
            a.cuts.len() == b.cuts.len() && !a.cuts.is_empty(),
            "distinct advance populations"
        );
        for (i, (x, y)) in a.cuts.iter().zip(&b.cuts).enumerate() {
            let u = &m.steps[x.slot];
            let v = &p.steps[y.slot];
            ensure!(
                u == v
                    && x.parent == y.parent
                    && x.part == y.part
                    && same_slices(&a.slices[i], &b.slices[i]),
                "independent course mismatch at window {i}"
            );
        }
        Ok(Pair {
            master: a,
            print: b,
        })
    }
}
impl Pair {
    pub(crate) fn verify(
        &self,
        m: &Book,
        p: &Book,
        master: &Snapshot<'_>,
        print: &Snapshot<'_>,
    ) -> Result<[Vec<etuschlopf::z1::WrittenAdvance>; 2]> {
        Ok([
            m.attest(master, &self.master)?,
            p.attest(print, &self.print)?,
        ])
    }

    // Compare chronology separately, without granting voice equivalence.
    // Called only after the independent endpoint verification. Any changed
    // voice still fails the strict preflight comparison in verify().
    pub(crate) fn compare_endpoint(&self, final_pair: &Pair) -> Result<(usize, usize)> {
        ensure!(
            self.master == final_pair.master,
            "master changed after preflight"
        );
        let mut endpoint = final_pair.print.clone();
        let initial = &self.print;
        ensure!(
            initial.voices.len() == endpoint.voices.len(),
            "different voice count"
        );
        let changed = initial
            .voices
            .iter()
            .zip(&endpoint.voices)
            .filter(|(a, b)| a != b)
            .count();
        let mut covered = BTreeSet::new();
        for hit in endpoint.slices.iter_mut().flatten() {
            let at_start = initial
                .voices
                .get(hit.slot)
                .context("unknown endpoint slot")?;
            ensure!(
                endpoint.voices.get(hit.slot) == Some(&hit.voice),
                "unbound endpoint label"
            );
            if &hit.voice != at_start {
                covered.insert(hit.source);
                hit.voice.clone_from(at_start);
            }
        }
        endpoint.voices.clone_from(&initial.voices);
        ensure!(endpoint == *initial, "different rest, attack or time");
        Ok((changed, covered.len()))
    }

    pub(crate) fn report(&self, m: &Book, p: &Book) -> String {
        let count = self
            .master
            .slices
            .iter()
            .flatten()
            .map(|h| h.source)
            .collect::<BTreeSet<_>>()
            .len();
        let hits = self.master.slices.iter().map(Vec::len).sum::<usize>();
        let mut lines = format!(
            "ForwardOrigin: windows={} sources={count} slices={hits} master_before={} master_after={} print_before={} print_after={} authority=none\n",
            m.cuts.len(),
            m.before,
            m.after,
            p.before,
            p.after
        );
        for (i, (x, y)) in m.cuts.iter().zip(&p.cuts).enumerate() {
            let item = &m.steps[x.slot];
            lines.push_str(&format!("ForwardRest: window={} bar={} unit={} staff={} voice={} from={} to={} parent_from={} parent_to={} part={} master={}-{}:{}-{} print={}-{}:{}-{}\n",
                i+1,item.bar,item.unit,item.staff,item.voice,item.at,item.end,x.parent.0,x.parent.1,x.part,
                x.origin.0,x.origin.1,x.emitted.0,x.emitted.1,y.origin.0,y.origin.1,y.emitted.0,y.emitted.1));
            for (a, b) in self.master.slices[i].iter().zip(&self.print.slices[i]) {
                let t = &m.steps[a.slot];
                lines.push_str(&format!("ForwardCover: window={} from={} to={} source={} attack={} fragment={} part={} onset={} end={} master_voice={} print_voice={}\n",
                    i+1,a.from,a.to,a.source,a.attack,a.fragment,a.part,t.at,t.end,a.voice,b.voice));
            }
        }
        lines
    }
}

#[cfg(test)]
#[path = "forward_origin_tests.rs"]
mod tests;
