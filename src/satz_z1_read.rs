use super::*;
use marks::Marks;

fn pitch(n: Node<'_, '_>) -> Outcome<EventKind> {
    if let Some(r) = one(n, "rest")? {
        require(one(n, "pitch")?.is_none() && one(n,"accidental")?.is_none(), "rest shape")?;
        fields(r, "display-step display-octave")?;
        if r.children().any(|c| c.is_element()) {
            require(
                matches!(
                    val(r, "display-step")?,
                    "A" | "B" | "C" | "D" | "E" | "F" | "G"
                ),
                "rest step",
            )?;
            let octave = num::<u8>(val(r, "display-octave")?)?;
            require(octave <= 9, "rest octave")?;
            let mut tags = r.children().filter(Node::is_element);
            require(tags.next().is_some_and(|c| c.has_tag_name("display-step"))
                && tags.next().is_some_and(|c| c.has_tag_name("display-octave"))
                && tags.next().is_none(), "rest coordinates")?;
        }
        return Ok(EventKind::Rest);
    }
    let p = one(n, "pitch")?.ok_or_else(|| bad("pitch"))?;
    fields(p, "step alter octave")?;
    let step = val(p, "step")?;
    let offset = match step {
        "C" => 0,
        "D" => 2,
        "E" => 4,
        "F" => 5,
        "G" => 7,
        "A" => 9,
        "B" => 11,
        _ => return Err(bad("step")),
    };
    let oct: i8 = num(val(p, "octave")?)?;
    require((0..=9).contains(&oct),"pitch octave")?;
    let raw = one(p, "alter")?.map(leaf).transpose()?.unwrap_or("0");
    // MusicXML alter is decimal. Only exact integral semitone values
    // have a representation in this MIDI-based reader.
    let alter=if let Some((whole,fraction))=raw.split_once('.') {
        require(!fraction.is_empty() && fraction.bytes().all(|c|c==b'0'),"fractional alteration")?;
        whole
    } else { raw };
    let alter=alter.strip_prefix('+').unwrap_or(alter);
    require(!raw.starts_with("+-"),"invalid alteration sign")?;
    let (a, s) = match alter {
        "0" => (0, ""),
        "1" => (1, "#"),
        "-1" => (-1, "b"),
        "2" => (2, "##"),
        "-2" => (-2, "bb"),
        _ => return Err(bad("alter")),
    };
    if let Some(sign)=one(n,"accidental")? {
        let written=match leaf(sign)? {
            "natural"=>0,
            "sharp"|"natural-sharp"=>1,
            "flat"|"natural-flat"=>-1,
            "double-sharp"|"sharp-sharp"=>2,
            "flat-flat"=>-2,
            _=>return Err(bad("unsupported accidental")),
        };
        require(a==written,"accidental contradicts pitch")?;
    }
    let m = (i16::from(oct) + 1) * 12 + offset + a;
    require((0..=127).contains(&m), "MIDI range")?;
    Ok(EventKind::Head {
        midi: m as u8,
        written: format!("{step}{s}{oct}"),
    })
}
fn staff(n: Node<'_, '_>, count: u8) -> Outcome<u8> {
    let s = match one(n, "staff")? {
        Some(v) => num(leaf(v)?)?,
        None if count == 1 => 1,
        _ => return Err(bad("staff missing")),
    };
    require(s > 0 && s <= count, "staff")?;
    Ok(s)
}
fn duration(n: Node<'_, '_>, unit: i64) -> Outcome<i64> {
    require(unit > 0, "divisions missing")?;
    positive(val(n, "duration")?)?
        .checked_mul(unit)
        .ok_or_else(overflow)
}
fn shape(n: Node<'_, '_>, len: i64, scale: i64, grace: bool) -> Outcome<String> {
    let typ = one(n, "type")?.map(leaf).transpose()?;
    let dots = n.children().filter(|x| x.has_tag_name("dot")).count();
    let ratio = one(n, "time-modification")?;
    let (a, b) = if let Some(r) = ratio {
        fields(r, "actual-notes normal-notes")?;
        (
            positive(val(r, "actual-notes")?)?,
            positive(val(r, "normal-notes")?)?,
        )
    } else {
        (1, 1)
    };
    if let Some(t) = typ {
        let d = match t {
            "whole" => 1,
            "half" => 2,
            "quarter" => 4,
            "eighth" => 8,
            "16th" => 16,
            "32nd" => 32,
            "64th" => 64,
            "128th" => 128,
            "256th" => 256,
            "512th" => 512,
            "1024th" => 1024,
            _ => return Err(bad("type")),
        };
        let m = 1_i128
            .checked_shl(dots.try_into().map_err(|_| overflow())?)
            .filter(|x| *x > 0)
            .ok_or_else(overflow)?;
        let product = |v: [i128; 4]| {
            v.into_iter()
                .try_fold(1_i128, i128::checked_mul)
                .ok_or_else(overflow)
        };
        if !grace {
            require(
                product([len.into(), d, m, a.into()])?
                    == product([
                        scale.into(),
                        4,
                        m.checked_add(m - 1).ok_or_else(overflow)?,
                        b.into(),
                    ])?,
                "written duration",
            )?
        }
    } else {
        require(dots == 0 && ratio.is_none() && !grace, "unknown note shape")?
    }
    let mut shape = format!("{typ:?}:{dots}:{a}:{b}");
    for c in n.children().filter(|c| {
        c.is_element()
            && matches!(
                c.tag_name().name(),
                "grace"
                    | "rest"
                    | "stem"
                    | "accidental"
                    | "notehead"
                    | "beam"
                    | "notations"
                    | "type"
                    | "dot"
            )
    }) {
        shape.push_str(&n.document().input_text()[c.range()]);
    }
    Ok(shape)
}
fn scale(doc: &Document<'_>) -> Outcome<i64> {
    let mut s = 1;
    for n in doc
        .descendants()
        .filter(|n| n.has_tag_name("divisions") || n.has_tag_name("beat-type"))
    {
        let d = positive(leaf(n)?)?;
        let (mut a, mut b) = (s, d);
        while b != 0 {
            (a, b) = (b, a % b)
        }
        s = (s / a).checked_mul(d).ok_or_else(overflow)?;
    }
    Ok(s)
}
pub(super) fn read(xml: &str, edges: groups::Edges) -> Outcome<Score> {
    read_advances(xml, edges, &[])
}

#[path = "satz_z1_inventory.rs"]
pub(super) mod readings;
pub use readings::{inventory,inventory_with_stems,inventory_with_voices,inventory_with_sources};
pub(super) use readings::verified_inventory;

// Staff-wide directions are timed after all backups. Keep every
// beam and every cursor check of the strict paired reader.
pub(super) fn direct_scene(xml:&str,edges:groups::Edges,proof:&[WrittenAdvance])->Outcome<Score>{
    parse_cursor(xml,edges,proof,CursorRead::Direct,&mut None)
}
pub(super) fn read_advances(xml: &str, edges: groups::Edges, proof:&[WrittenAdvance]) -> Outcome<Score> {
    parse(xml, edges, proof, &mut None)
}

// Only the private inventory visitor ever supplies a collector. The normal
// reader retains the original early return at every gate.
fn parse(xml: &str, edges: groups::Edges, proof: &[WrittenAdvance],
         audit: &mut Option<readings::Local>) -> Outcome<Score> {
    parse_cursor(xml, edges, proof, CursorRead::Paired, audit)
}
// Only the clock comparison may present a neutral cursor. The Plan reader,
// the raw reader and the inventory retain their separate, strict entry points.
#[derive(Clone,Copy,PartialEq,Eq)]
enum CursorRead{Direct,Paired,Printed,Time,BeamPaired,BeamPrint,Mixed,MasterTime}
// Paired (labelled) advances only. This score is private to the clock
// comparison. It is never passed to a layout or a print projection.
pub(super) fn master_times(xml:&str,proof:&[WrittenAdvance])->Outcome<Score>{
    parse_cursor(xml,Map::new(),proof,CursorRead::MasterTime,&mut None)
}
// Isolated proof of the sounding clock and complete beam graph. Display
// failures remain attached to this reading and cannot authorize engraving.
pub(super) fn beam_course(xml:&str,edges:groups::Edges,proof:&[WrittenAdvance],neutral:bool)->Outcome<Score>{
    let mode=if neutral { CursorRead::BeamPrint } else { CursorRead::BeamPaired };
    parse_cursor(xml,edges,proof,mode,&mut None)
}
pub(super) fn mixed_beams(xml:&str,edges:groups::Edges,proof:&[WrittenAdvance])->Outcome<Score>{
    parse_cursor(xml,edges,proof,CursorRead::Mixed,&mut None)
}
pub(super) fn neutral_clock(xml:&str, edges:groups::Edges, proof:&[WrittenAdvance])->Outcome<Score>{
    require(!proof.is_empty(),"no printed rest history")?;
    parse_cursor(xml, edges, proof, CursorRead::Printed, &mut None)
}
pub(super) fn neutral_times(xml:&str,proof:&[WrittenAdvance])->Outcome<Score>{
    require(!proof.is_empty(),"no printed rest history")?;
    parse_cursor(xml, Map::new(), proof, CursorRead::Time, &mut None)
}
fn parse_cursor(xml:&str, edges: groups::Edges, proof:&[WrittenAdvance], mode:CursorRead,
         audit:&mut Option<readings::Local>)->Outcome<Score>{
    let mut advances=proof.iter();
    let d = Document::parse(xml).map_err(|e| bad(e.to_string()))?;
    let root = d.root_element();
    require(root.has_tag_name("score-partwise"), "partwise")?;
    fields(
        root,
        "work movement-number movement-title identification defaults credit part-list part",
    )?;
    let part = one(root, "part")?.ok_or_else(|| bad("one part"))?;
    fields(part, "measure")?;
    let scale = scale(&d)?;
    let time = |v| Time::new(v, scale as u64);
    let mut out = Score::default();
    if matches!(mode,CursorRead::BeamPaired|CursorRead::BeamPrint|CursorRead::Mixed){
        out.transit=Some(projection::course::Transit::default());
    }
    let mut marks = Marks::new(edges);
    let mut unit = 0;
    let mut count = 1_u8;
    let mut meter = None;
    let mut start = 0_i64;
    let total = part
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .count();
    let mut extras = Vec::new();
    let mut formats: Vec<String> = Vec::new();
    for bar in part.children().filter(Node::is_element) {
        let bid = out.bars.len() as Id + 1;
        if let Some(log) = audit { log.gaps.begin(bid,start); }
        let mut cursor = start;
        let mut high = start;
        let mut anchor: Option<(Id, i64, i64)> = None;
        let mut lanes = Map::new();
        let mut pending: Map<(u8, String), Vec<usize>> = Map::new();
        let mut forward_no = 0;
        for n in bar.children().filter(Node::is_element) {
            let mut add = |staff, voice: String, kind, shown| -> Outcome<Id> {
                let id = (total + extras.len()) as Id + 1;
                formats.push(match n.tag_name().name() {
                    "direction" | "barline" => xml[n.range()].into(),
                    _ => String::new(),
                });
                extras.push(Event {
                    id,
                    heads: vec![],
                    bar: bid,
                    staff,
                    voice,
                    at: time(cursor)?,
                    end: time(cursor)?,
                    kind,
                    print_note: None,
                    visible: shown,
                    grace: None,
                    chord: None,
                });
                Ok(id)
            };
            if !n.has_tag_name("note") {
                anchor = None
            }
            match n.tag_name().name() {
                "attributes" => {
                    fields(n, "divisions staves key time clef")?;
                    if let Some(x) = one(n, "divisions")? {
                        require(cursor == start && high == start, "mid-bar divisions")?;
                        unit = scale / positive(leaf(x)?)?
                    }
                    if let Some(x) = one(n, "staves")? {
                        require(bid == 1 && high == 0, "changing staff count")?;
                        count = num(leaf(x)?)?;
                        require(matches!(count, 1 | 2), "staves")?
                    }
                    let mut unique = Set::new();
                    for c in n.children().filter(|c| {
                        c.is_element() && !c.has_tag_name("staves") && !c.has_tag_name("divisions")
                    }) {
                        require(
                            !c.attributes().any(|a| {
                                matches!(
                                    a.name(),
                                    "after-barline"
                                        | "additional"
                                        | "size"
                                        | "print-object"
                                        | "print-spacing"
                                        | "show-number"
                                        | "show-type"
                                ) && !(a.name() == "print-object" && a.value() == "yes")
                            }),
                            "unresolved explicit attribute display",
                        )?;
                        let kind = match c.tag_name().name() {
                            "time" => {
                                fields(c, "beats beat-type")?;
                                let a = positive(val(c, "beats")?)?;
                                let b = positive(val(c, "beat-type")?)?;
                                require(
                                    cursor == start
                                        && high == start
                                        && c.attribute("number").is_none(),
                                    "meter scope",
                                )?;
                                meter = Some(
                                    (scale / b)
                                        .checked_mul(a)
                                        .and_then(|v| v.checked_mul(4))
                                        .ok_or_else(overflow)?,
                                );
                                EventKind::Meter(custody::meter_display(c, a, b)?)
                            }
                            "key" => {
                                fields(c, "fifths mode")?;
                                let k: i8 = num(val(c, "fifths")?)?;
                                require((-7..=7).contains(&k), "key")?;
                                EventKind::Key(k.to_string())
                            }
                            "clef" => {
                                fields(c, "sign line")?;
                                EventKind::Clef(format!("{}{}", val(c, "sign")?, val(c, "line")?))
                            }
                            _ => return Err(bad("attribute")),
                        };
                        let range = if let Some(v) = c.attribute("number") {
                            let s = num(v)?;
                            s..=s
                        } else if c.has_tag_name("clef") {
                            1..=1
                        } else {
                            1..=count
                        };
                        for st in range {
                            require(
                                st > 0 && st <= count && unique.insert((st, c.tag_name().name())),
                                "attribute scope",
                            )?;
                            add(st, String::new(), kind.clone(), visible(c)?)?;
                        }
                    }
                }
                "backup" => {
                    if let Some(log) = audit { log.gaps.rewind(); }
                    fields(n, "duration")?;
                    cursor = cursor
                        .checked_sub(duration(n, unit)?)
                        .ok_or_else(overflow)?;
                    require(cursor >= start, "backup across bar")?
                }
                "forward" => {
                    forward_no += 1;
                    if let Some(log) = audit {
                        // Report the same block even if this very duration is unreadable.
                        let at = cursor;
                        let end = fields(n,"duration staff voice").and_then(|_| {
                            at.checked_add(duration(n,unit)?).ok_or_else(overflow)
                        });
                        log.gaps.advance(bid,forward_no,n,at..end.as_ref().copied().unwrap_or(at));
                        cursor = end?;
                        if let Some(prev)=n.prev_siblings().skip(1).find(Node::is_element)
                            && prev.has_tag_name("note") && prev.children().any(|v|v.has_tag_name("rest"))
                            && let (Ok(st),Ok(voice))=(val(n,"staff").and_then(num::<u8>),val(n,"voice"))
                            && let Some(rest)=out.events.last()
                            && rest.bar==bid && rest.kind==EventKind::Rest && rest.end==time(at)?
                            && rest.staff==st && rest.voice==voice && cursor>at {
                            log.rest_tails.insert(rest.id,(forward_no,time(cursor)?));
                        }
                        high = high.max(cursor);
                        continue;
                    }
                    let Some(record) = advances.next() else {
                        return Err(bad(format!(
                            "bar {bid}: forward lacks original rest or alignment receipt"
                        )));
                    };
                    fields(n,"duration staff voice")?;
                    let len=duration(n,unit)?;
                    let end=cursor.checked_add(len).ok_or_else(overflow)?;
                    require(n.attributes().len()==0 && record.bytes==n.range() && record.bar==bid
                        && (if !(mode==CursorRead::Mixed && one(n,"voice")?.is_some()) && !matches!(mode,CursorRead::Direct|CursorRead::Paired|CursorRead::BeamPaired|CursorRead::MasterTime) {
                            one(n,"staff")?.is_none() && one(n,"voice")?.is_none()
                                && (1..=count).contains(&record.staff) && !record.voice.is_empty()
                        } else { record.staff==staff(n,count)? && record.voice==val(n,"voice")? })
                        && record.unit>0 && record.unit.checked_mul(unit)==Some(scale)
                        && record.at.checked_mul(unit)==Some(cursor-start)
                        && record.end.checked_mul(unit)==Some(end-start),
                        "changed rest advance")?;
                    // A proven cursor carries no attack, visible pause or beam anchor.
                    if (mode==CursorRead::BeamPrint || mode==CursorRead::Mixed && one(n,"voice")?.is_none()) && let Some(log)=&mut out.transit {
                        log.observe(out.events.len(),record,time(cursor)?,time(end)?);
                    }
                    cursor=end;
                    high=high.max(end);
                }
                "print" => {
                    fields(n, "system-layout staff-layout page-layout measure-layout")?;
                }
                "direction" if n.descendants().any(|x| x.has_tag_name("metronome")) => {
                    fields(n, "direction-type staff sound voice")?;
                    let dt = one(n, "direction-type")?.ok_or_else(|| bad("tempo"))?;
                    fields(dt, "metronome")?;
                    let m = one(dt, "metronome")?.ok_or_else(|| bad("tempo"))?;
                    fields(m, "beat-unit per-minute beat-unit-dot")?;
                    let beat = val(m, "beat-unit")?;
                    let bpm = val(m, "per-minute")?;
                    positive(bpm.strip_prefix("ca. ").unwrap_or(bpm))?;
                    let dot = if one(m, "beat-unit-dot")?.is_some() {
                        "."
                    } else {
                        ""
                    };
                    if let Some(sound) = one(n, "sound")? {
                        require(
                            sound.attributes().len() == 1 && sound.attribute("tempo").is_some(),
                            "unsupported tempo attributes",
                        )?;
                    }
                    add(
                        staff(n, count)?,
                        one(n, "voice")?
                            .map(leaf)
                            .transpose()?
                            .unwrap_or("")
                            .to_owned(),
                        EventKind::Tempo(format!("{beat}{dot}={bpm}")),
                        visible(n)?,
                    )?;
                }
                "direction" => marks.direction(n, staff(n, count)?, cursor, &mut add)?,
                "barline" => {
                    fields(n, "bar-style")?;
                    require(
                        visible(n)? && matches!(bar_style(n)?, "regular" | "light-heavy"),
                        "unsupported barline",
                    )?;
                    require(
                        n.attribute("location").unwrap_or("right") == "right"
                            && cursor == high
                            && n.next_siblings().skip(1).all(|c| !c.is_element()),
                        "barline location",
                    )?;
                    for st in 1..=count {
                        add(st, String::new(), EventKind::Barline, visible(n)?)?;
                    }
                }
                "note" => {
                    fields(
                        n,
                        "grace chord pitch rest duration tie voice type dot accidental time-modification stem notehead staff beam notations",
                    )?;
                    let st = staff(n, count)?;
                    let voice = val(n, "voice")?.to_owned();
                    require(!voice.is_empty() && voice.trim()==voice,"ambiguous voice label")?;
                    let lane = (st, voice.clone());
                    let grace = one(n, "grace")?.is_some();
                    let chord = one(n, "chord")?.is_some();
                    let kind = pitch(n)?;
                    let rest = kind == EventKind::Rest;
                    require(!rest || (!chord && !grace), "rest chord/grace")?;
                    let len = if grace {
                        require(
                            one(n, "duration")?.is_none() && !chord,
                            "grace duration/chord",
                        )?;
                        0
                    } else {
                        duration(n, unit)?
                    };
                    let idx = out.events.len();
                    let id = idx as Id + 1;
                    let (at, host) = if chord {
                        let (h, a, d) = anchor.ok_or_else(|| bad("orphan chord"))?;
                        let first = out.event(h);
                        require(
                            first.voice == voice
                                && first.staff == st
                                && first.kind != EventKind::Rest
                                && len <= d,
                            "chord host",
                        )?;
                        (a, Some(h))
                    } else {
                        anchor = (!grace && !rest).then_some((id, cursor, len));
                        (cursor, None)
                    };
                    let end = at.checked_add(len).ok_or_else(overflow)?;
                    if let Some(log) = audit {
                        log.gaps.note(bid,lane.clone(),at..end,rest,n);
                    }
                    if grace {
                        pending.entry(lane.clone()).or_default().push(idx)
                    } else if !chord {
                        if let Some(g) = pending.remove(&lane) {
                            require(!rest, "grace to rest")?;
                            for (i, p) in g.into_iter().enumerate() {
                                let ev = &mut out.events[p];
                                require(ev.at == time(at)?, "grace target time")?;
                                ev.grace = Some((id, i.try_into().map_err(|_| overflow())?));
                            }
                        }
                        // A backup may emit disjoint earlier notes of the same lane.
                        // Test both neighbours in musical time, not the last XML note.
                        let intervals = lanes
                            .entry(lane.clone())
                            .or_insert_with(Map::<i64, i64>::new);
                        if !(intervals
                            .range(..at)
                            .next_back()
                            .is_none_or(|(_, last)| *last <= at)
                            && intervals
                                .range(at..)
                                .next()
                                .is_none_or(|(next, _)| end <= *next))
                        {
                            if let Some(log) = audit {
                                let (from,to)=(time(at)?,time(end)?);
                                let conflict=out.events.iter().filter(|e|e.bar==bid && e.staff==st && e.voice==voice
                                    && e.grace.is_none() && e.chord.is_none()
                                    && projection::before(e.at,to)
                                    && projection::before(from,e.end))
                                    .map(|e|e.id).collect::<Vec<_>>();
                                log.issue(bid, id, "Stimmüberlappung", "Stimmbelegung",
                                    format!("System={st} Stimme={voice} Zeit={at}..{end}/{scale} Konflikt={conflict:?}"));
                                log.collision(id,conflict);
                            } else {
                                return Err(bad(format!(
                                    "bar {bid}, event {id}, staff {st}: overlapping voice {voice}"
                                )));
                            }
                        }
                        if audit.is_some() {
                            // Keep the union for subsequent independent intersections,
                            // including nested intervals and reverse XML order.
                            readings::merge(intervals, at, end);
                        } else {
                            intervals.insert(at, end);
                        }
                        cursor = end;
                        high = high.max(end);
                    }
                    let shown = visible(n)?;
                    if let Some(h) = one(n, "notehead")? {
                        require(visible(h)? && leaf(h)? == "normal", "unproven head")?
                    }
                    require(shown || rest, "hidden head")?;
                    require(
                        shown || n.attribute("print-spacing") != Some("no"),
                        "rest spacing",
                    )?;
                    out.shapes.push(shape(n, len, scale, grace)?);
                    out.events.push(Event {
                        id,
                        heads: vec![],
                        bar: bid,
                        staff: st,
                        voice,
                        at: time(at)?,
                        end: time(end)?,
                        kind,
                        print_note: Some(idx),
                        visible: shown,
                        grace: None,
                        chord: host,
                    });
                    if let Err(why) = marks.note(n, id, grace, matches!(mode,CursorRead::Time|CursorRead::MasterTime), audit.as_mut(), &mut out) {
                        if let Some(log) = audit {
                            log.group(bid, id, why);
                        } else {
                            return Err(bad(format!("bar {bid}, event {id}: {why:?}")));
                        }
                    }
                }
                tag => return Err(bad(format!("unsupported measure child {tag}"))),
            }
        }
        require(
            pending.is_empty() && high > start,
            "empty bar or dangling grace",
        )?;
        if let Some(m) = meter {
            require(
                high - start == m || bar.attribute("implicit") == Some("yes") && high - start < m,
                "bar duration",
            )?
        }
        out.bars.push(Bar {
            id: bid,
            start: time(start)?,
            end: time(high)?,
        });
        start = high;
    }
    require(
        !out.bars.is_empty() && out.events.len() == total,
        "note coverage",
    )?;
    require(advances.next().is_none(),"unused cursor evidence")?;
    if let Err(why) = marks.finish(&mut out) {
        if let Some(log) = audit {
            log.end_group(&out, why);
        } else {
            return Err(why);
        }
    }
    out.shapes.extend(formats);
    out.events.extend(extras);
    // A clock-only reading uses the same onset rule as the bound print
    // course. Unlike a beam observation it must propagate every shift error.
    let by_onset = out.transit.is_some() || matches!(mode,CursorRead::Direct|CursorRead::Time|CursorRead::MasterTime)
        || audit.as_ref().is_some_and(|log|log.checked_onsets);
    if let Err(why)=shifts(&mut out,audit,by_onset) {
        if let Some(log)=&mut out.transit { log.display=Some(why); }
        else { return Err(why); }
    }
    Ok(out)
}

// Apply only to the spelling. MusicXML pitch is sounding, including under 8va.
// Resolve after backups so a second voice sees the same staff interval.
fn shifts(out: &mut Score, audit: &mut Option<readings::Local>, by_onset: bool) -> Outcome<()> {
    let before = |a: Time, b: Time| {
        i128::from(a.num) * i128::from(b.den) < i128::from(b.num) * i128::from(a.den)
    };
    let mut used = Set::new();
    let mut staff_intervals=Map::<u8,Vec<(Time,Time)>>::new();
    for link in &out.links {
        let LinkKind::Octave(delta) = link.kind else {
            continue;
        };
        let points = link
            .events
            .iter()
            .map(|&id| out.event(id).clone())
            .collect::<Vec<_>>();
        // An unvoiced direction applies to all note onsets on its staff.
        // The pitch of an already struck note cannot change at the stop.
        let staff_scope=points.len()>=2
            && points.iter().all(|e|e.voice.is_empty() && e.staff==points[0].staff);
        // Scope follows the paired direction endpoints. An onset proof is
        // separately required to let a held note cross the stop.
        let staff_wide = by_onset && staff_scope;
        let mut voices = Set::new();
        for pair in points.windows(2) {
            let a = &pair[0];
            let b = &pair[1];
            if staff_wide {
                let prior=staff_intervals.entry(a.staff).or_default();
                require(before(a.at,b.at) && prior.iter().all(|&(l,r)|!before(a.at,r)||!before(l,b.at)),
                    "overlapping staff octave lines")?;
                prior.push((a.at,b.at));
            }
            let mut found = false;
            for e in &mut out.events {
                if e.staff != a.staff || before(e.at, a.at) || !before(e.at, b.at) {
                    continue;
                }
                if let EventKind::Head { written, .. } = &mut e.kind {
                    if !used.insert(e.id) || (!staff_wide && before(b.at, e.end)) {
                        if let Some(log) = audit {
                            log.issue(e.bar, e.id, "Oktavgrenze", "Oktavplanung",
                                format!("System={} Ende={:?} Grenze={:?}", e.staff, e.end, b.at));
                            log.unresolved.insert(e.id);
                        } else {
                            return Err(bad(format!(
                                "bar {}, event {}, staff {}: overlap or split octave, end {:?}, boundary {:?}",
                                e.bar, e.id, e.staff, e.end, b.at
                            )));
                        }
                    }
                    if staff_wide && before(b.at,e.end) && let Some(log)=audit
                        && log.checked_onsets && !log.unresolved.contains(&e.id) {
                        log.onset(e.bar,e.id,"Oktavgrenze",format!("System={} Ende={:?} Grenze={:?}",e.staff,e.end,b.at));
                    }
                    if e.at == a.at {
                        found = true;
                        voices.insert(e.voice.clone());
                    }
                    if !a.voice.is_empty() && a.voice != e.voice {
                        if let Some(log) = audit {
                            log.issue(e.bar, e.id, "Oktavstimme", "Oktavplanung", format!("System={}", e.staff));
                            log.unresolved.insert(e.id);
                        } else {
                            return Err(bad("octave voice"));
                        }
                    }
                    let split = written
                        .find(|c: char| c == '-' || c.is_ascii_digit())
                        .ok_or_else(|| bad("octave pitch"))?;
                    let octave: i16 = num(&written[split..])?;
                    *written = format!("{}{}", &written[..split], octave - i16::from(delta) / 12);
                }
            }
            if !found {
                if let Some(log) = audit {
                    log.issue(a.bar, a.id, "Oktavanker", "Oktavplanung", format!("System={}", a.staff));
                } else {
                    return Err(bad("unanchored octave segment"));
                }
            }
        }
        if staff_scope && voices.len()>1 && (by_onset || audit.is_none()) {
            if let Some(log)=audit && log.checked_onsets {
                log.onset(points[0].bar,points[0].id,"Oktavstimme",format!("System={} Stimmen={voices:?}",points[0].staff));
            }
            // No synthetic voice for a simultaneous attack in multiple voices.
            continue;
        }
        if voices.len() != 1 {
            if let Some(log) = audit {
                if !voices.is_empty() {
                    log.issue(points[0].bar, points[0].id, "Oktavstimme", "Oktavplanung",
                        format!("System={} Stimmen={voices:?}", points[0].staff));
                }
                continue;
            }
            return Err(bad(format!(
                "bar {}, staff {}: ambiguous octave voice {voices:?}",
                points[0].bar, points[0].staff
            )));
        }
        let voice = voices.first().ok_or_else(|| bad("octave without head"))?;
        for p in &points {
            out.events[p.id as usize - 1].voice = voice.clone();
            for e in &mut out.events {
                if e.at == p.at
                    && e.staff == p.staff
                    && matches!(&e.kind,EventKind::Text(s) if matches!(s.as_str(),"8va"|"8vb"|"15ma"|"15mb"))
                {
                    e.voice = voice.clone();
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod silence_tests {
    use super::*;
    #[test]
    fn rest_position_requires_both_coordinates_in_order() {
        for (fields,valid) in [
            ("",true),
            ("<display-step>C</display-step><display-octave>0</display-octave>",true),
            ("<display-step>H</display-step><display-octave>4</display-octave>",false),
            ("<display-step>C</display-step>",false),
            ("<display-octave>3</display-octave><display-step>B</display-step>",false),
            ("<display-step>F</display-step><display-octave>10</display-octave>",false),
        ] {
            let xml=format!("<note><rest>{fields}</rest></note>");
            let doc=Document::parse(&xml).unwrap();
            assert_eq!(pitch(doc.root_element()).is_ok(),valid);
        }
    }
    #[test]
    fn onset_clock_preserves_held_end_and_rejects_repeated_shift() {
        let t=|n|Time::new(n,1).unwrap();
        let marker=|id,at|Event{id,heads:vec![],bar:1,staff:1,voice:String::new(),
            at:t(at),end:t(at),kind:EventKind::Text("8va".into()),print_note:None,
            visible:true,grace:None,chord:None};
        let mut s=Score::default();
        s.events.push(marker(1,0));
        s.events.push(marker(2,1));
        s.events.push(Event{heads:vec![1],voice:"v".into(),end:t(2),
            kind:EventKind::Head{midi:72,written:"C5".into()},..marker(3,0)});
        s.links.push(Link{id:1,kind:LinkKind::Octave(12),events:vec![1,2]});
        shifts(&mut s,&mut None,true).unwrap();
        assert_eq!(s.events[2].end,t(2));
        assert_eq!(s.events[2].kind,EventKind::Head{midi:72,written:"C4".into()});
        s.links.push(s.links[0].clone());
        assert!(shifts(&mut s,&mut None,true).is_err());
    }
    #[test]
    fn explicit_accidentals_and_decimal_alterations_are_exact() {
        for (step,alter,sign,expected) in [
            ("B","1.00","sharp",Some((72,"B#4"))),
            ("C","-1.0","flat",Some((59,"Cb4"))),
            ("C","+2","double-sharp",Some((62,"C##4"))),
            ("D","-2","flat-flat",Some((60,"Dbb4"))),
            ("C","0","natural",Some((60,"C4"))),
            ("C","1","flat",None),("D","0.5","natural",None),
            ("D","+-1","flat",None),("C","1.01","sharp",None),
            ("G","-1","unknown",None)]{
            let xml=format!("<note><pitch><step>{step}</step><alter>{alter}</alter><octave>4</octave></pitch><accidental>{sign}</accidental></note>");
            let doc=Document::parse(&xml).unwrap();
            assert_eq!(pitch(doc.root_element()).ok(),expected.map(|(midi,w)|EventKind::Head{midi,written:w.into()}));
        }
    }

}
