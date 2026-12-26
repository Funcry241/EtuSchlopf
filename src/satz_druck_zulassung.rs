//! Admission for a source-bound job, independent of the requested output mode.
//! The XML engraving and the fixed page paths have separate physical units.
use super::{Prepared, pdf, prepare_bound, transport::Profile};
use crate::{vertrag::*, z1::BeamGroup, z2, z6};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;

#[path = "satz_druck_zeichen.rs"]
mod zeichen;
#[path="satz_druck_commit.rs"]
mod commit;
#[path="satz_regel_z.rs"]
mod regel_z;
type Trace<'a> = crate::z1::projection::course::Reading<'a>;
pub struct Sheet {
    replay: Option<Box<commit::Replay>>,
    committed_reading: Option<Box<commit::Replay>>,
    render: String,
    master: String,
    prepared: Prepared,
    pub anchors: usize,
    pub groups: usize,
    pub chords: usize,
    pub rests: usize,
}
type Span = std::ops::Range<usize>;
pub struct RestBatch {
    pub pre: Box<str>,
    pub post: String,
    pub spans: Vec<(Span, Span)>,
}

fn location(n: roxmltree::Node<'_, '_>) -> String {
    let owner = n.ancestors().find(|a| matches!(a.tag_name().name(), "note" | "forward" | "backup"));
    let field = |key: &str| owner.and_then(|a| a.children().find(|c| c.has_tag_name(key)))
        .and_then(|c| c.text()).unwrap_or("–");
    let bar = n.ancestors().find(|a| a.has_tag_name("measure"))
        .and_then(|a| a.attribute("number")).unwrap_or("–");
    format!("Takt {bar}, System {}, Stimme {}, Element {}", field("staff"), field("voice"), n.tag_name().name())
}

fn document(xml: &str) -> Result<roxmltree::Document<'_>> {
    Ok(roxmltree::Document::parse_with_options(xml, roxmltree::ParsingOptions {
        allow_dtd: true, ..Default::default()
    })?)
}

fn check_boundary(source: &str, expected: &[String], target: &str) -> Result<()> {
    let actual = signature(target)?;
    if expected == actual { return Ok(()); }
    let i = expected.iter().zip(&actual).position(|(a,b)| a != b)
        .unwrap_or(expected.len().min(actual.len()));
    let describe = |xml: &str, tokens: &[String]| -> Result<String> {
        let doc = document(xml)?;
        let at = doc.descendants().filter(|n| n.is_element() && !n.has_tag_name("stem")
            && !n.ancestors().any(|a| a.has_tag_name("print"))).nth(i);
        Ok(at.map(|n| format!("{} [{}]", location(n), tokens[i].chars().take(100).collect::<String>()))
            .unwrap_or_else(|| "Dokumentende".into()))
    };
    bail!("partition endpoint: erwartet {}, erhalten {}", describe(source, expected)?, describe(target, &actual)?)
}

// The cursor journal checks run, onset, unit and lane. Independently constrain
// each boundary here so a receipt can never pardon a neighbouring change.
impl RestBatch {
    fn check(&self) -> Result<()> {
        ensure!(!self.spans.is_empty(), "empty rest exchange");
        let a = document(&self.pre)?;
        let b = document(&self.post)?;
        let mut left = a.descendants().filter(|n| n.has_tag_name("note"));
        let mut right = b.descendants().filter(|n| n.has_tag_name("forward"));
        let (mut x, mut y) = (0, 0);
        for (old, new) in &self.spans {
            let note = left.find(|n| n.range() == *old).context("missing rest boundary")?;
            let step = right.find(|n| n.range() == *new).with_context(|| location(note))?;
            let duration = |n: roxmltree::Node<'_, '_>| -> Option<i64> {
                let mut ds = n.children().filter(|c| c.has_tag_name("duration"));
                let d = ds.next()?.text()?.trim().parse().ok()?;
                (ds.next().is_none() && d > 0).then_some(d)
            };
            ensure!(self.pre[x..old.start].trim() == self.post[y..new.start].trim()
                && note.parent().is_some_and(|p| p.has_tag_name("measure"))
                && note.attributes().len() == 0
                && note.children().filter(|n| n.has_tag_name("rest")).count() == 1
                && note.descendants().skip(1).filter(|n| n.is_element()).all(|n|
                    n.attributes().len() == 0 && matches!(n.tag_name().name(),
                    "rest" | "display-step" | "display-octave" | "duration" | "staff" | "voice" | "type" | "dot"))
                && step.attributes().len() == 0
                && step.descendants().skip(1).filter(|n| n.is_element()).all(|n|
                    n.attributes().len() == 0 && n.has_tag_name("duration"))
                && duration(note).is_some() && duration(note) == duration(step),
                "unzulässige Pausenersetzung bei {}", location(note));
            x = old.end;
            y = new.end;
        }
        ensure!(self.pre[x..].trim() == self.post[y..].trim(), "changed rest suffix");
        Ok(())
    }
}

fn verify_partition(before: &str, after: &str, edits: &[(usize,usize,String)], late: &[RestBatch]) -> Result<()> {
    let mut expected = partition_signature(before, edits)?;
    let mut source = before;
    for batch in late {
        check_boundary(source, &expected, &batch.pre)?;
        batch.check()?;
        source = &batch.post;
        expected = signature(source)?;
    }
    check_boundary(source, &expected, after)
}

// The final beam writer can repartition pitched heads after scene planning.
// Replay only its pre-bound scalar edits. Never infer a label from the output.
impl Sheet {
    pub fn bind_partition(&mut self, before: &str, after: &str, edits: &[(usize, usize, String)], late: &[RestBatch]) -> Result<()> {
        ensure!(self.render == before && (!edits.is_empty() || !late.is_empty()), "partition origin");
        verify_partition(before, after, edits, late)?;
        self.render = after.to_owned();
        Ok(())
    }

    pub fn prepared(&self) -> &Prepared {
        &self.prepared
    }
    pub fn verify_xml(&self, master: &str, render: &str) -> Result<()> {
        ensure!(
            score_signature(&self.master,&[],true)? == score_signature(master,&[],true)?,
            "Master changed after approval"
        );
        ensure!(
            score_signature(&self.render,&[],true)? == score_signature(render,&[],true)?,
            "notation changed after approval"
        );
        Ok(())
    }
    pub fn read_native(&self, bytes: &[u8]) -> Result<(Vec<Profile>, usize)> {
        pdf::check(self.prepared.scene(), bytes)
    }
}
// Only MusicXML layout directives and the companion's stem direction are
// outside the musical signature. Physical stems belong to the verified scene.
pub fn verify_master_layout(before: &str, after: &str) -> Result<()> {
    ensure!(score_signature(before, &[], true)? == score_signature(after, &[], true)?,
        "Masterlayout: musikalische Änderung nach Szenenfreigabe");
    Ok(())
}

fn signature(s: &str) -> Result<Vec<String>> {
    partition_signature(s, &[])
}

fn partition_signature(s: &str, edits: &[(usize, usize, String)]) -> Result<Vec<String>> {
    score_signature(s, edits, false)
}

fn score_signature(s: &str, edits: &[(usize, usize, String)], keep_stems: bool) -> Result<Vec<String>> {
    let mut pending = BTreeMap::new();
    for (a, b, label) in edits {
        ensure!(label.parse::<u32>().is_ok_and(|v| v > 0) && label.bytes().all(|c| c.is_ascii_digit())
            && pending.insert((*a,*b),label.as_str()).is_none(), "invalid partition");
    }
    let doc = roxmltree::Document::parse_with_options(
        s,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )?;
    let mut tokens = Vec::new();
    for n in doc.descendants().filter(|n| n.is_element()) {
        if n.ancestors().any(|a| a.has_tag_name("print")) {
            continue;
        }
        let key = n.tag_name().name();
        if key == "stem" && !keep_stems {
            ensure!(
                n.parent().is_some_and(|p| p.has_tag_name("note"))
                    && n.attributes().len() == 0
                    && matches!(n.text(), Some("up" | "down")),
                "stem"
            );
            continue;
        }
        let attrs = n
            .attributes()
            .filter(|a| !(key == "measure" && a.name() == "width"))
            .map(|a| (a.name(), a.value()))
            .collect::<BTreeMap<_, _>>();
        let mut value = n.text().unwrap_or("").trim();
        if key == "voice" && !pending.is_empty() && let Some(text) = n.first_child()
            && let Some(expected) = pending.remove(&(text.range().start, text.range().end)) {
            let note = n.parent().context("missing voice owner")?;
            ensure!(note.has_tag_name("note") && note.children().any(|c| c.has_tag_name("pitch"))
                && note.children().filter(|c| c.has_tag_name("voice")).count() == 1
                && text.is_text() && n.children().count() == 1 && value != expected, "foreign partition");
            value = expected;
        }
        tokens.push(format!("{} {key} {attrs:?} {value}", n.ancestors().count()));
    }
    ensure!(pending.is_empty(), "unmatched partition");
    Ok(tokens)
}
fn tempo_matches(bpm: &str, sound: Option<&str>) -> bool {
    let Some(value) = sound else { return false };
    if let Some(approx) = bpm.strip_prefix("ca. ") {
        let (Ok(mark), Ok(performance)) = (approx.parse::<u32>(), value.parse::<f64>()) else {
            return false;
        };
        return mark > 0
            && performance.is_finite()
            && performance > 0.
            && (f64::from(mark) - performance).abs() < 0.5;
    }
    if value == bpm {
        return true;
    }
    // An integral metronome marking can be encoded in MIDI only to the
    // nearest whole microsecond per quarter. Require its exact inverse.
    let (Ok(mark), Ok(sound)) = (bpm.parse::<u32>(), value.parse::<f64>()) else {
        return false;
    };
    if mark == 0 || !sound.is_finite() {
        return false;
    }
    let micros = (60_000_000. / f64::from(mark)).round();
    (1.0..=16_777_215.0).contains(&micros) && sound == 60_000_000. / micros
}
// MusicXML sound is always measured in quarter notes per minute.
// A dotted beat changes the unit, not the printed metronome number.
fn written_tempo(unit:&str,dotted:bool,mark:&str,sound:Option<&str>)->bool{
    if unit=="quarter" && !dotted{return tempo_matches(mark,sound)}
    let eighths=match unit{"eighth"=>1,"quarter"=>2,"half"=>4,"whole"=>8,_=>return false};
    let approximate=mark.strip_prefix("ca. ");
    let (Ok(rate),Some(value))=(approximate.unwrap_or(mark).parse::<u32>(),sound.and_then(|s|s.parse::<f64>().ok()))else{return false};
    if rate==0 || !value.is_finite() || value<=0.{return false}
    let scale=f64::from(eighths)*if dotted{0.75}else{0.5};
    if approximate.is_some(){return (value/scale-f64::from(rate)).abs()<0.5}
    let quarters=f64::from(rate)*scale;
    let micros=(60_000_000./quarters).round();
    value==quarters || ((1.0..=16_777_215.0).contains(&micros) && value==60_000_000./micros)
}
fn directions(xml: &str, p: &Plan) -> Result<usize> {
    let d = roxmltree::Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )?;
    ensure!(
        !d.descendants().any(|x| x.has_tag_name("transpose")),
        "transpose"
    );
    let mut tempo = Vec::new();
    let mut marks = p
        .events
        .iter()
        .filter(|e| matches!(&e.kind,EventKind::Other(k) if k.starts_with("octave:")));
    let mut labels = BTreeMap::new();
    let mut shifts = 0;
    let mut spans = Vec::new();
    for dir in d.descendants().filter(|n| n.has_tag_name("direction")) {
        let get = |key: &str| {
            dir.descendants()
                .find(|c| c.has_tag_name(key))
                .and_then(|n| n.text())
                .context("metronome")
        };
        if let Some(n) = dir.descendants().find(|c| c.has_tag_name("octave-shift")) {
            let staff = get("staff")?.parse::<u8>()?;
            let mark = marks.next().context("missing octave event")?;
            let mut candidates = p
                .links
                .iter()
                .filter(|l| matches!(l.kind, LinkKind::Octave(_)) && l.events.contains(&mark.id));
            let link = candidates.next().context("missing octave link")?;
            let LinkKind::Octave(delta) = link.kind else {
                bail!("octave")
            };
            let action = n.attribute("type").context("octave action")?;
            let first = mark.id == link.events[0];
            let last = link.events.last() == Some(&mark.id);
            let word = match (delta.unsigned_abs(), delta > 0) {
                (12, true) => "8va",
                (12, false) => "8vb",
                (24, true) => "15ma",
                (24, false) => "15mb",
                _ => bail!("octave size"),
            };
            let words = dir
                .descendants()
                .filter(|v| v.has_tag_name("words"))
                .collect::<Vec<_>>();
            ensure!(
                mark.staff == staff
                    && candidates.next().is_none()
                    && link.events.len() >= 2
                    && dir
                        .descendants()
                        .filter(|x| x.is_element())
                        .all(|x| matches!(
                            x.tag_name().name(),
                            "direction" | "direction-type" | "staff" | "octave-shift" | "words"
                        ))
                    && dir
                        .descendants()
                        .filter(|x| x.has_tag_name("octave-shift"))
                        .count()
                        == 1
                    && n.attributes()
                        .all(|a| matches!(a.name(), "size" | "type" | "number"))
                    && dir.attribute("placement")
                        == Some(if delta > 0 { "above" } else { "below" })
                    && matches!(
                        (delta.unsigned_abs(), n.attribute("size")),
                        (12, Some("8")) | (24, Some("15"))
                    )
                    && (words.is_empty()
                        || (!first
                            && !last
                            && words.len() == 1
                            && words[0].text() == Some(word)
                            && words[0].attributes().len() == 1
                            && words[0].attribute("font-style") == Some("italic"))),
                "octave scope"
            );
            let number = n.attribute("number").unwrap_or("1");
            let expected = if first {
                if delta > 0 { "down" } else { "up" }
            } else if last {
                "stop"
            } else {
                "continue"
            };
            ensure!(
                action == expected && labels.insert(mark.id, (number, staff, mark.at)).is_none(),
                "octave action"
            );
            shifts += 1;
            continue;
        }
        let bpm = get("per-minute")?;
        let beat = get("beat-unit")?;
        let staff = get("staff")?.parse::<u8>()?;
        let sound = dir
            .children()
            .find(|x| x.has_tag_name("sound"))
            .and_then(|n| n.attribute("tempo"));
        let dots=dir.descendants().filter(|n|n.has_tag_name("beat-unit-dot")).collect::<Vec<_>>();
        let dotted=!dots.is_empty();
        ensure!(dots.len()<=1 && dots.iter().all(|n|n.attributes().len()==0 && !n.has_children()
                && n.parent().is_some_and(|p|p.has_tag_name("metronome")))
            && written_tempo(beat,dotted,bpm,sound),"tempo");
        let suffix=if dotted{"."}else{""};
        tempo.push((staff, format!("{beat}{suffix}={bpm}")));
    }
    ensure!(
        tempo
            .iter()
            .map(|(s, t)| (*s, t))
            .eq(p
                .events
                .iter()
                .filter_map(|e| if let EventKind::Tempo(t) = &e.kind {
                    Some((e.staff, t))
                } else {
                    None
                })),
        "tempo mismatch"
    );
    // A later XML voice may rewind behind a stop already serialized.
    // Use the independently reconstructed time order of each link.
    let earlier = |x: Time, y: Time| {
        i128::from(x.num) * i128::from(y.den) < i128::from(y.num) * i128::from(x.den)
    };
    for g in p
        .links
        .iter()
        .filter(|l| matches!(l.kind, LinkKind::Octave(_)))
    {
        ensure!(g.events.len() >= 2, "octave length");
        let (number, staff, start) = labels.remove(&g.events[0]).context("octave start")?;
        let mut tail = start;
        for id in &g.events[1..] {
            let (n, s, t) = labels.remove(id).context("unbound shift")?;
            ensure!(
                number == n && staff == s && earlier(tail, t),
                "octave order"
            );
            tail = t;
        }
        ensure!(
            spans
                .iter()
                .all(|&(s, l, r)| s != staff || !earlier(start, r) || !earlier(l, tail)),
            "octave overlap"
        );
        spans.push((staff, start, tail));
    }
    ensure!(
        marks.next().is_none() && labels.is_empty(),
        "unpaired octave"
    );
    Ok(tempo.len() + shifts)
}
fn error(e: Stop) -> anyhow::Error {
    anyhow::anyhow!("{e:?}")
}
fn remove(todo: &mut Vec<String>, entry: &str) -> Result<()> {
    let j = todo
        .iter()
        .position(|v| v == entry)
        .with_context(|| format!("missing obligation {entry}"))?;
    todo.swap_remove(j);
    Ok(())
}
fn chord_parent(e: &Event, p: &Plan) -> Result<()> {
    let root = p
        .events
        .iter()
        .find(|x| Some(x.id) == e.chord)
        .context("chord")?;
    ensure!(
        root.visible
            && root.chord.is_none()
            && root.grace.is_none()
            && e.grace.is_none()
            && !root.heads.is_empty()
            && !e.heads.is_empty()
            && e.heads.iter().all(|id| !root.heads.contains(id))
            && matches!(root.kind, EventKind::Head { .. })
            && matches!(e.kind, EventKind::Head { .. })
            && (root.bar, root.at, root.end, root.staff, &root.voice)
                == (e.bar, e.at, e.end, e.staff, &e.voice),
        "unbound chord"
    );
    Ok(())
}
// A stop has no glyph of its own. Its ink is the directed end hook of
// the same octave span. Admit only complete, unbroken single-system spans.
fn octave_receipt(p: &Plan, scene: &Scene, e: &Event) -> Result<()> {
    let a = |id| {
        scene
            .layout
            .anchors
            .iter()
            .find(|x| x.event == id)
            .context("octave anchor")
    };
    let end = a(e.id)?;
    let link = p
        .links
        .iter()
        .find(|l| {
            matches!(l.kind, LinkKind::Octave(_)) && l.events.len() == 2 && l.events[1] == e.id
        })
        .context("octave pair")?;
    let LinkKind::Octave(delta) = link.kind else {
        bail!("shift")
    };
    let first = link.events[0];
    let start = a(first)?;
    ensure!(
        start.system == end.system && start.point.y == end.point.y && start.point.x < end.point.x,
        "octave alignment"
    );
    let page = scene.layout.systems.get(end.system).context("system")?.page;
    let paths = &scene.pages.get(page).context("page")?.paths;
    let mut ink = scene
        .pages
        .iter()
        .flat_map(|x| &x.paths)
        .filter(|x| x.link == Some(link.id));
    let path = ink.next().context("missing octave line")?;
    ensure!(
        ink.next().is_none()
            && paths.contains(path)
            && !path.fill
            && path.stroke_sp == Some(0.1)
            && path.owners == link.events
            && path.commands.len() >= 4
            && path.commands.len().is_multiple_of(2),
        "octave contour"
    );
    let (dashes, hook) = path.commands.split_at(path.commands.len() - 2);
    let mut prev = start.point.x;
    for pair in dashes.as_chunks::<2>().0 {
        let [Command::Move(u), Command::Line(v)] = pair else {
            bail!("octave dash")
        };
        ensure!(
            u.x > prev && u.x < v.x && v.x <= end.point.x && u.y == end.point.y && v.y == u.y,
            "dash binding"
        );
        prev = v.x;
    }
    ensure!(
        matches!(hook,[Command::Move(x),Command::Line(y)]
        if *x==end.point && x.x==y.x && y.y==x.y+f64::from(delta.signum())),
        "end hook"
    );
    Ok(())
}
fn prove_glyphs(
    p: &Plan,
    q: &Prepared,
    groups: &BTreeMap<Id, Vec<Id>>,
    todo: &mut Vec<String>,
    binding: Option<&Trace<'_>>,
) -> Result<[usize; 3]> {
    let (metrics, glyphs) = z2::measure_inner(p, q.style(), groups, binding).map_err(error)?;
    ensure!(!glyphs.is_empty(), "missing font trace");
    let mut audit = Audit {
        failures: vec![],
        unverified: vec![],
    };
    let mut refs = vec![];
    let scene = q.scene();
    let mut stops = Vec::new();
    let mut chords = 0;
    zeichen::hooks(p, scene, todo)?;
    let mut rests = 0;
    let anchor = |id| {
        scene
            .layout
            .anchors
            .iter()
            .find(|a| a.event == id)
            .context("anchor")
    };
    for e in p
        .events
        .iter()
        .filter(|e| e.visible && e.kind != EventKind::Barline)
    {
        if matches!(&e.kind,EventKind::Other(k) if k=="octave:stop") {
            if binding.is_some() {
                zeichen::octave(p, scene, e)?;
            } else {
                octave_receipt(p, scene, e)?;
            }
            stops.push(e.id);
            continue;
        }
        let a = anchor(e.id)?;
        let page = scene.layout.systems.get(a.system).context("system")?.page;
        let blank_key = matches!(&e.kind,EventKind::Key(v) if v=="0")
            && metrics
                .signs
                .iter()
                .any(|m| m.event == e.id && m.ink.is_empty());
        let continuation = matches!(&e.kind,EventKind::Other(k)if k=="octave:continue");
        // C major has no sign to draw on any route; the anchor check proves
        // that nothing was drawn and that no earlier key had to be cancelled.
        if blank_key || (binding.is_some() && continuation) {
            zeichen::silent_anchor(p, scene, e, blank_key)?;
            stops.push(e.id);
            continue;
        }
        let local = metrics
            .signs
            .iter()
            .find(|m| m.event == e.id)
            .and_then(|m| m.ink.first())
            .context("glyph")?;
        let mut moved = local.clone();
        let mv = |v: &mut Point| {
            v.x += a.point.x;
            v.y += a.point.y;
        };
        for op in &mut moved.commands {
            match op {
                Command::Move(u) | Command::Line(u) => mv(u),
                Command::Cubic(u, v, w) => {
                    mv(u);
                    mv(v);
                    mv(w)
                }
                Command::Close => (),
            }
        }
        let mut positions = scene
            .pages
            .get(page)
            .context("page")?
            .paths
            .iter()
            .enumerate()
            .filter(|(_, r)| r.reproduces(&moved));
        let (index, _) = positions.next().context("missing ink")?;
        ensure!(positions.next().is_none(), "ambiguous ink");
        refs.push(z6::Glyph {
            event: e.id,
            kind: &e.kind,
            local,
            page,
            index,
        });
        if e.kind == EventKind::Rest {
            remove(
                todo,
                &format!("Pausenumriss am Anker separat belegen {}", e.id),
            )?;
            rests += 1;
        }
        if let Some(parent) = e.chord {
            chord_parent(e, p)?;
            remove(todo, &format!("Vorschlag/Akkord {} Herkunft", e.id))?;
            chords += 1;
            if binding.is_some() {
                continue;
            }
            // Only a displaced, diatonic second on its own chord stem may
            // share the ink envelope. Never waive a rest or a foreign voice.
            let contact = format!("Überdeckung {} / {parent}", e.id);
            if todo.contains(&contact) {
                let b = anchor(parent)?;
                let dx = (a.point.x - b.point.x).abs();
                let dy = (a.point.y - b.point.y).abs();
                ensure!(
                    a.system == b.system && (dy - 0.5).abs() < 1e-8 && (1.0..=1.5).contains(&dx),
                    "chord displacement"
                );
                let shared=scene.pages[page].paths.iter().any(|path|path.owners==[parent] && path.stroke_sp.is_some_and(|w|w>0.0 && w<dx && !path.fill)
                    && matches!(path.commands.as_slice(),[Command::Move(x),Command::Line(y)] if x.x==y.x && (x.y-y.y).abs()>1.0
                        && path.stroke_sp.is_some_and(|w|(x.x-a.point.x.max(b.point.x)-w/2.0).abs()<1e-8)
                        && x.y.min(y.y)<=a.point.y && a.point.y<=x.y.max(y.y)));
                ensure!(shared, "no common stem");
                remove(todo, &contact)?;
            }
        }
    }
    if binding.is_some() {
        zeichen::chords(p, scene, todo)?;
    }
    z6::glyphs(&mut audit, p, scene, &refs);
    for id in stops {
        remove(&mut audit.unverified, &format!("Zeichenherkunft {id}"))?;
    }
    let last = scene.layout.systems.last().context("last system")?;
    let (a, b, c) = z2::LIGHT_HEAVY;
    z6::light_heavy(&mut audit, scene, last.id, last.bounds.right, [a, b, c]);
    let ends = p
        .events
        .iter()
        .filter(|e| e.visible && e.kind == EventKind::Barline)
        .collect::<Vec<_>>();
    ensure!(ends.len() == last.staff_mid_y.len(), "end bars");
    for end in ends {
        ensure!(
            last.bars.last() == Some(&end.bar)
                && scene.pages[last.page]
                    .paths
                    .iter()
                    .filter(|path| path.owners.contains(&end.id) && path.stroke_sp.is_some())
                    .count()
                    == 2,
            "barline"
        );
        remove(
            &mut audit.unverified,
            &format!("Zeichenherkunft {}", end.id),
        )?;
    }
    ensure!(
        audit.failures.is_empty() && audit.unverified.is_empty(),
        "glyph audit {audit:?}"
    );
    Ok([refs.len(), chords, rests])
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Declaration {
    Playback { midi: u8 },
    Grace { host: Id },
}
// A grace note is engraved before the whole chord of its main note. The plan
// points to the first head of that chord, the clock to the main note itself.
fn chord_host(member: &Event, root: &Event, declared: Declaration) -> bool {
    member.chord == Some(root.id)
        && member.visible
        && member.grace.is_none()
        && (member.bar, member.at, member.end, member.staff, &member.voice)
            == (root.bar, root.at, root.end, root.staff, &root.voice)
        && matches!(member.heads.as_slice(), [host] if declared == Declaration::Grace { host: *host })
}

// Independent of the text in the source record. A missing declaration,
// wrong host, reused row or a source with unexpected ink blocks admission.
fn special_sources(
    p: &Plan,
    declared: &BTreeMap<Id, Declaration>,
    todo: &mut Vec<String>,
) -> Result<()> {
    let mut remaining = declared.clone();
    for s in &p.source {
        if let Some(reason) = &s.inactive {
            ensure!(
                reason == "v2 playback"
                    && s.onset == s.end
                    && s.onset.num == 0
                    && !p.bindings.iter().any(|b| b.source == s.id)
                    && !p.events.iter().any(|e| e.heads.contains(&s.id))
                    && remaining.remove(&s.id) == Some(Declaration::Playback { midi: s.midi }),
                "unconfirmed playback"
            );
            remove(
                todo,
                &format!("Quelle {} inaktiv: {reason}, Vorbestand prüfen", s.id),
            )?;
        }
    }
    for e in p.events.iter().filter(|e| e.grace.is_some()) {
        let (target, _) = e.grace.context("grace")?;
        let root = p
            .events
            .iter()
            .find(|x| x.id == target)
            .context("missing main note")?;
        let ([id], [host]) = (e.heads.as_slice(), root.heads.as_slice()) else {
            bail!("grace identity")
        };
        ensure!(
            e.visible
                && root.visible
                && e.at == e.end
                && root.at != root.end
                && e.chord.is_none()
                && root.grace.is_none()
                && root.chord.is_none()
                && id != host
                && (root.bar, root.at, root.staff, &root.voice) == (e.bar, e.at, e.staff, &e.voice)
                && remaining.remove(id).is_some_and(|declared| {
                    declared == Declaration::Grace { host: *host }
                        || p.events.iter().any(|member| chord_host(member, root, declared))
                }),
            "unconfirmed grace {id} -> {host}"
        );
        remove(todo, &format!("Vorschlag/Akkord {} Herkunft", e.id))?;
    }
    ensure!(remaining.is_empty(), "unused clock declaration");
    Ok(())
}
pub fn certify(
    i: &Input,
    p: &Plan,
    q: &Prepared,
    groups: &BTreeMap<Id, Vec<Id>>,
    original: &[BeamGroup],
) -> Result<Sheet> {
    certify_timed(i, p, q, groups, original, &BTreeMap::new())
}
pub fn certify_timed(
    i: &Input,
    p: &Plan,
    q: &Prepared,
    groups: &BTreeMap<Id, Vec<Id>>,
    original: &[BeamGroup],
    declared: &BTreeMap<Id, Declaration>,
) -> Result<Sheet> {
    verify(i, p, q, groups, original, declared, (None,None,None))
}

pub fn printed(
    full: &crate::z1::projection::course::Printed,
    declared: &BTreeMap<Id, Declaration>,
) -> Result<(Prepared, Sheet)> {
    let (i, groups, beams) = full.inputs();
    let trace = full.reading();
    let q = prepare_bound(i, trace.plan, groups, Some(&trace),None).map_err(error)?;
    let sheet = verify(i, trace.plan, &q, groups, beams, declared, (Some(&trace),None,None))?;
    Ok((q, sheet))
}
/// Comparison only. Neither the carrier nor the permission can escape.
pub fn compare_at_breaks(
    full: &crate::z1::projection::course::Printed,
    declared: &BTreeMap<Id, Declaration>,
    prior: &Prepared,
) -> Result<Scene> {
    let (i,groups,beams)=full.inputs();
    let trace=full.reading();
    let reference=&prior.scene().layout;
    let q=prepare_bound(i,trace.plan,groups,Some(&trace),Some(reference)).map_err(error)?;
    let checked=verify(i,trace.plan,&q,groups,beams,declared,(Some(&trace),Some(reference),None))?;
    checked.verify_xml(&i.master_xml,&i.print_xml)?;
    Ok(std::sync::Arc::unwrap_or_clone(q.scene))
}
fn verify(
    i: &Input,
    p: &Plan,
    q: &Prepared,
    groups: &BTreeMap<Id, Vec<Id>>,
    original: &[BeamGroup],
    declared: &BTreeMap<Id, Declaration>,
    (binding, reference, master_plan): (Option<&Trace<'_>>, Option<&Layout>, Option<&Plan>),
) -> Result<Sheet> {
    ensure!(
        i.source == p.source
            && i.master_xml == p.master_xml
            && i.print_xml == p.print_xml
            && i.bindings == p.bindings
            && p.warnings == i.warnings
            && q.audit().failures.is_empty(),
        "source binding"
    );
    let mut todo = q.audit().unverified.clone();
    special_sources(p, declared, &mut todo)?;
    let mut audit = Audit {
        failures: vec![],
        unverified: vec![],
    };
    let members = original
        .iter()
        .map(|g| (g.level, g.members.iter().map(|id| vec![*id]).collect()))
        .collect::<Vec<_>>();
    z6::beams(&mut audit, p, &members);
    ensure!(
        audit.failures.is_empty() && audit.unverified.is_empty() && groups.len() == original.len(),
        "beam proof"
    );
    if !members.is_empty() {
        remove(
            &mut todo,
            "Balkenmitgliedschaft gegen authentische Originalgruppen mit z6::beams prüfen",
        )?;
    }
    for (xml, reading) in [(&i.master_xml, master_plan.unwrap_or(p)), (&i.print_xml,p)] {
        for _ in 0..directions(xml, reading)? {
            remove(&mut todo, "Richtungszeichen gesondert prüfen")?;
        }
    }
    let [anchors, chords, rests] = prove_glyphs(p, q, groups, &mut todo, binding)?;
    // Rebuild independently, before publication. This must reproduce
    // scene, style and audit, even when no PDF will be requested.
    let mirror = prepare_bound(i, p, groups, binding, reference).map_err(error)?;
    ensure!(
        mirror.snapshot() == q.snapshot()
            && mirror.scene() == q.scene()
            && mirror.audit() == q.audit()
            && mirror.style() == q.style(),
        "replay"
    );
    for entry in [
        "Plan mit PDF fehlt",
        "Plan ohne PDF fehlt",
        "Wiederholungsposition, Schriftquelle, Kollisionen und Druck getrennt prüfen",
    ] {
        remove(&mut todo, entry)?;
    }
    // A Sheet authorizes output of this immutable scene. The remaining
    // obligations need evidence from an actual execution and the paired run.
    todo.sort();
    let mut external = [
        "PDF fehlt",
        "Prozessspur fehlt",
        "Zweite Prozessspur, Altbestand, vollständige Zeichen- und Herkunftsprüfung separat erforderlich",
    ];
    external.sort();
    if todo != external {
        bail!("unproven {todo:?}");
    }
    Ok(Sheet {
        committed_reading: None,
        replay: Some(Box::new(commit::Replay{input:i.clone(),plan:p.clone(),groups:groups.clone(),beams:original.to_vec(),declared:declared.clone(),transit:binding.map(|t|(t.trace.clone(),t.projected))})),
        master: i.master_xml.clone(),
        render: i.print_xml.clone(),
        prepared: mirror,
        anchors,
        chords,
        rests,
        groups: groups.len(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn final_partition_requires_both_receipts_and_reports_the_first_difference() {
        let rest = "<note><rest><display-step>B</display-step><display-octave>4</display-octave></rest><duration>24</duration><voice>4</voice><type>16th</type><staff>2</staff></note>";
        let step = "<forward><duration>24</duration></forward>";
        let xml = |voice: &str, tail: &str| format!(r#"<measure number="X"><note><pitch><step>D</step></pitch><voice>{voice}</voice><staff>1</staff></note>  {tail}</measure>"#);
        let before = xml("3", rest);
        let pos = before.find('3').unwrap();
        let edits = [(pos,pos+1,"12".to_owned())];
        let pre = xml("12",rest);
        let after = xml("12",step);
        let batch = |p:&str,q:&str| {
            let range = |x:&str| x.find("</note>  ").unwrap()+9..x.find("</measure>").unwrap();
            RestBatch{pre:p.into(),post:q.into(),spans:vec![(range(p),range(q))]}
        };
        let late = [batch(&pre,&after)];
        verify_partition(&before,&after,&edits,&late).unwrap();
        let error = verify_partition(&before,&after,&edits,&[]).unwrap_err().to_string();
        assert!(error.contains("Takt X, System 2, Stimme 4, Element note"));
        assert!(verify_partition(&before,&after,&[],&late).is_err());
        for bad in [after.replace(">D<",">E<"),after.replace(">12<",">7<"),
            after.replace(">24<",">23<"),after.replace("</forward>","<voice>4</voice></forward>")] {
            assert!(verify_partition(&before,&bad,&edits,&late).is_err());
            assert!(verify_partition(&before,&bad,&edits,&[batch(&pre,&bad)]).is_err());
        }
        let decorated = pre.replace("<rest>","<notations/><rest>");
        assert!(batch(&decorated,&after).check().is_err());
    }

    #[test]
    fn partition_needs_exact_pitched_text_and_unique_edits() {
        let xml = "<m><note><pitch/><voice>2</voice></note><note><rest/><voice>3</voice></note></m>";
        let a = xml.find('2').unwrap();
        let b = xml.find('3').unwrap();
        let edit = (a, a + 1, String::from("12"));
        assert_eq!(partition_signature(xml, std::slice::from_ref(&edit)).unwrap(), signature(&xml.replace('2', "12")).unwrap());
        assert!(partition_signature(xml, &[edit.clone(), edit]).is_err());
        assert!(partition_signature(xml, &[(b,b+1,"2".into())]).is_err());
        assert!(partition_signature(xml, &[(a,a+1,"<x/>".into())]).is_err());
    }
    #[test]
    fn master_layout_keeps_stems_and_voice() {
        let a = "<measure><note><voice>1</voice><stem>up</stem></note></measure>";
        let b = a.replace("<measure>", "<measure width='700'><print new-system='yes'/>");
        assert!(verify_master_layout(a, &b).is_ok());
        assert!(verify_master_layout(a, &b.replace("up", "down")).is_err());
        assert!(verify_master_layout(a, &b.replace(">1<", ">2<")).is_err());
    }
    #[test]
    fn changes_in_time_voice_or_ink_are_not_layout() {
        let a = "<measure><note><duration>2</duration><voice>3</voice><stem>up</stem><beam>begin</beam></note></measure>";
        let sig = signature(a).unwrap();
        assert_eq!(
            sig,
            signature(
                &a.replace("up", "down")
                    .replace("<measure>", "<measure width='7'><print/>")
            )
            .unwrap()
        );
        for b in [
            a.replace('2', "1"),
            a.replace('3', "1"),
            a.replace("begin", "end"),
            a.replace("stem", "tie"),
            a.replace("beam", "slur"),
        ] {
            assert_ne!(sig, signature(&b).unwrap());
        }
    }
}

#[cfg(test)]
mod written_clock_tests {
    use super::*;
    #[test]
    fn only_explicit_approximation_can_explain_rounding() {
        assert!(tempo_matches("ca. 96", Some("95.9")));
        assert!(tempo_matches("96", Some("96")));
        for other in ["95.5", "96.5", "NaN", "-1", "97.0"] {
            assert!(!tempo_matches("ca. 96", Some(other)));
        }
        assert!(!tempo_matches("96", Some("95.9")));
        assert!(!tempo_matches("ca. 96", None));
    }
    #[test]
    fn dotted_beats_need_the_exact_quarter_equivalent(){
        assert!(written_tempo("quarter",true,"80",Some("120")));
        assert!(written_tempo("quarter",true,"ca. 43",Some("64.39098123189318")));
        assert!(!written_tempo("quarter",true,"43",Some("64.39098123189318")));
        assert!(!written_tempo("quarter",true,"ca. 43",Some("63.75")));
        assert!(!written_tempo("quarter",true,"ca. 43",Some("65.25")));
        assert!(written_tempo("eighth",true,"81",Some("60.75")));
        for s in ["80","119.99","120.001","NaN"]{assert!(!written_tempo("quarter",true,"80",Some(s)))}
        assert!(!written_tempo("quarter",false,"80",Some("120")));
        assert!(!written_tempo("quarter",true,"80",None));
    }
    #[test]
    fn exact_midi_inverse_does_not_authorize_nearby_tempo() {
        for bpm in [83, 97, 111, 137, 158, 181] {
            let micros = (60_000_000.0 / f64::from(bpm)).round();
            for delta in [-1., 0., 1.] {
                let sound = (60_000_000.0 / (micros + delta)).to_string();
                assert_eq!(tempo_matches(&bpm.to_string(), Some(&sound)), delta == 0.);
            }
        }
    }
    #[test]
    fn a_grace_note_may_belong_to_any_head_of_its_printed_chord() {
        let p = crate::z1::plan(&crate::beispiel::input()).unwrap();
        let root = p.events.iter().find(|e| e.visible && e.heads.len() == 1).unwrap().clone();
        let mut member = root.clone();
        member.id = 900;
        member.chord = Some(root.id);
        member.heads = vec![901];
        let declared = Declaration::Grace { host: 901 };
        assert!(chord_host(&member, &root, declared));
        assert!(!chord_host(&member, &root, Declaration::Grace { host: 902 }));
        assert!(!chord_host(&member, &root, Declaration::Playback { midi: 60 }));
        let mut other = member.clone();
        other.voice.push('9');
        assert!(!chord_host(&other, &root, declared));
        member.chord = None;
        assert!(!chord_host(&member, &root, declared));
    }
    #[test]
    fn playback_text_is_never_an_independent_declaration() {
        let mut p = crate::z1::plan(&crate::beispiel::input()).unwrap();
        let zero = Time::new(0, 1).unwrap();
        p.source.push(Source {
            id: 111,
            midi: 61,
            onset: zero,
            end: zero,
            inactive: Some("v2 playback".into()),
        });
        let verify = |p: &Plan, map: BTreeMap<Id, Declaration>| {
            let mut todo = vec!["Quelle 111 inaktiv: v2 playback, Vorbestand prüfen".to_owned()];
            special_sources(p, &map, &mut todo).is_ok() && todo.is_empty()
        };
        let row = |id, midi| BTreeMap::from([(id, Declaration::Playback { midi })]);
        assert!(!verify(&p, BTreeMap::new()));
        assert!(!verify(&p, row(112, 61)));
        assert!(!verify(&p, row(111, 62)));
        assert!(verify(&p, row(111, 61)));
        p.bindings.push(Binding {
            source: 111,
            master_notes: vec![1],
            print_notes: vec![1],
        });
        assert!(!verify(&p, row(111, 61)));
    }
}
