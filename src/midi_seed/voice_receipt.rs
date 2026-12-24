//! Only the complete exact MIDI path issues this receipt. Identification is
//! by carried source and byte range. Pitch and time are checks, never keys.
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ExactVoicePlace {
    pub(crate) isolated_edges: bool,
    pub(crate) staff: u8,
    pub(crate) slot: u8,
    pub(crate) voice: usize,
    pub(crate) pitch: i32,
    pub(crate) start: i64,
    pub(crate) end: i64,
    pub(crate) ranked: bool,
    pub(crate) open_reason: Option<super::bound_duration::OpenRank>,
    pub(crate) relaxed: bool,
    pub(crate) parts: Vec<Range<i64>>,
}

#[derive(Clone, Debug)]
pub(crate) struct VoicePlanV {
    places: BTreeMap<usize, ExactVoicePlace>,
    divisions: i64,
    digest: u64,
}

impl VoicePlanV {
    pub(super) fn seal(places: BTreeMap<usize, ExactVoicePlace>, divisions: i64) -> Result<Self> {
        ensure!(
            divisions > 0 && !places.is_empty(),
            "Missing metric voice plan"
        );
        let mut occupied = BTreeMap::<_, Vec<_>>::new();
        for (&id, p) in &places {
            ensure!(
                p.ranked == p.open_reason.is_none()
                    && p.slot < 4
                    && matches!(p.staff, 1 | 2)
                    && p.voice == usize::from(p.staff) + 2 * usize::from(p.slot)
                    && p.start >= 0
                    && p.start < p.end,
                "Invalid early place {id}"
            );
            ensure!(!p.isolated_edges || p.slot > 0 && p.parts.len() == 1,
                "Invalid isolated voice claim at {id}");
            let mut cursor = p.start;
            for part in &p.parts {
                ensure!(
                    part.start == cursor && part.end > cursor,
                    "Source {id} interrupted at {cursor}"
                );
                cursor = part.end;
            }
            ensure!(cursor == p.end, "Incomplete source {id}");
            occupied
                .entry(p.voice)
                .or_default()
                .push((p.start, p.end, id));
        }
        for lane in occupied.values_mut() {
            lane.sort_unstable();
            let mut previous: Option<&ExactVoicePlace> = None;
            let mut keys = BTreeSet::new();
            for &(_, _, id) in lane.iter() {
                let p = &places[&id];
                if let Some(last) = previous
                    && last.end > p.start
                {
                    ensure!(
                        last.start == p.start && (last.end == p.end || (p.relaxed && last.relaxed)),
                        "Overlap on voice {} at source {id}",
                        p.voice
                    );
                } else {
                    keys.clear();
                }
                ensure!(keys.insert(p.pitch), "Unison copies share slot at {id}");
                previous = Some(p);
            }
        }
        let mut plan = Self {
            places,
            divisions,
            digest: 0,
        };
        plan.digest = plan.hash();
        Ok(plan)
    }
    fn hash(&self) -> u64 {
        // Versioned little-endian FNV-1a, in increasing source ID order.
        let mut h = 14695981039346656037_u64;
        let mut add = |x: i64| {
            for byte in x.to_le_bytes() {
                h = (h ^ u64::from(byte)).wrapping_mul(1099511628211)
            }
        };
        add(3);
        add(self.divisions);
        add(self.places.len() as i64);
        for (&id, p) in &self.places {
            for n in [
                id as i64,
                i64::from(p.staff),
                i64::from(p.slot),
                p.voice as i64,
                i64::from(p.pitch),
                p.start,
                p.end,
                match p.open_reason {
                    None => 0,
                    Some(super::bound_duration::OpenRank::OverlappingPitchRanges) => 1,
                    Some(super::bound_duration::OpenRank::LongerThanPeak) => 2,
                },
                i64::from(p.relaxed),
                i64::from(p.isolated_edges),
                p.parts.len() as i64,
            ] {
                add(n)
            }
            for r in &p.parts {
                add(r.start);
                add(r.end);
            }
        }
        h
    }
    pub(super) fn isolated_edges(&self, source: usize) -> bool {
        self.places.get(&source).is_some_and(|p| p.isolated_edges)
    }

    pub(crate) fn divisions(&self) -> i64 { self.divisions }
    pub(crate) fn fingerprint(&self) -> u64 {
        self.digest
    }
    pub(crate) fn read(&self, expected: u64) -> Result<&BTreeMap<usize, ExactVoicePlace>> {
        ensure!(
            self.digest == expected && self.digest == self.hash(),
            "Foreign or altered voice receipt"
        );
        Ok(&self.places)
    }
    pub(crate) fn verify_xml(
        &self,
        stage: &str,
        xml: &str,
        heads: impl IntoIterator<Item = (usize, Range<usize>)>,
    ) -> Result<()> {
        let result = self.verify(xml, heads);
        result.with_context(|| format!("VoicePlanV/{stage} receipt={:016x}", self.digest))
    }
    fn verify(
        &self,
        xml: &str,
        heads: impl IntoIterator<Item = (usize, Range<usize>)>,
    ) -> Result<()> {
        let places = self.read(self.digest)?;
        let mut claimed = BTreeMap::new();
        for (id, bytes) in heads {
            let raw = xml.get(bytes.clone()).context("Foreign receipt range")?;
            let start = bytes.start + (raw.len() - raw.trim_start().len());
            ensure!(
                claimed
                    .insert(start, (id, start + raw.trim().len()))
                    .is_none(),
                "Repeated head for {id}"
            );
        }
        let doc = roxmltree::Document::parse(xml)?;
        let mut parts = doc
            .root_element()
            .children()
            .filter(|n| n.has_tag_name("part"));
        let part = parts.next().context("Missing part")?;
        ensure!(parts.next().is_none(), "Unbound part");
        let mut intervals = BTreeMap::<usize, Vec<_>>::new();
        let mut chosen_divisions = None;
        let mut origin = 0i64;
        for bar in part.children().filter(|n| n.has_tag_name("measure")) {
            let mut cursor = origin;
            let mut high = origin;
            let mut anchor = None;
            for n in bar.children().filter(|n| n.is_element()) {
                let child = |name: &str| n.children().find(|c| c.has_tag_name(name));
                let scalar = |name: &str| child(name).and_then(|c| c.text()).map(str::trim);
                if n.has_tag_name("attributes")
                    && let Some(s) = scalar("divisions")
                {
                    chosen_divisions = Some(s.parse::<i64>()?);
                }
                let tag = n.tag_name().name();
                if !matches!(tag, "backup" | "forward" | "note") {
                    continue;
                }
                let scale = chosen_divisions.context("No divisions")?;
                let beats = scalar("duration")
                    .context("No duration")?
                    .parse::<i64>()?
                    .checked_mul(self.divisions)
                    .context("Duration overflow")?;
                ensure!(
                    beats > 0 && scale > 0 && beats % scale == 0,
                    "Non-integral interval"
                );
                let len = beats / scale;
                if tag == "backup" {
                    cursor = cursor.checked_sub(len).context("Invalid backup")?;
                    ensure!(cursor >= origin, "Negative position");
                    anchor = None;
                    continue;
                }
                let chord = child("chord").is_some();
                let at = if chord {
                    let (at, _, _) = anchor.context("Missing chord anchor")?;
                    at
                } else {
                    let at = cursor;
                    cursor = cursor.checked_add(len).context("Clock overflow")?;
                    anchor = None;
                    at
                };
                let end = at.checked_add(len).context("End overflow")?;
                high = high.max(end);
                if tag == "forward" || child("rest").is_some() {
                    continue;
                }
                let (id, limit) = claimed
                    .remove(&n.range().start)
                    .context("Pitched note lacks a receipt")?;
                ensure!(limit == n.range().end, "Foreign head range for {id}");
                let p = places.get(&id).context("Unknown source")?;
                let staff = scalar("staff").context("No staff")?.parse::<u8>()?;
                let voice = scalar("voice").context("No voice")?.parse::<usize>()?;
                ensure!(
                    (staff, voice) == (p.staff, p.voice),
                    "source={id} at={at} expected=({},{}) actual=({staff},{voice})",
                    p.staff,
                    p.voice
                );
                if chord {
                    ensure!(
                        anchor == Some((at, end, voice)),
                        "Chord place mismatch at source {id}"
                    );
                } else {
                    anchor = Some((at, end, voice));
                }
                let pitch = child("pitch").context("Missing pitch")?;
                let read = |field: &str| {
                    pitch
                        .children()
                        .find(|v| v.has_tag_name(field))
                        .and_then(|v| v.text())
                };
                let step = match read("step") {
                    Some("C") => 0,
                    Some("D") => 2,
                    Some("E") => 4,
                    Some("F") => 5,
                    Some("G") => 7,
                    Some("A") => 9,
                    Some("B") => 11,
                    _ => anyhow::bail!("Invalid step"),
                };
                let midi = 12 * (read("octave").context("No octave")?.parse::<i32>()? + 1)
                    + step
                    + read("alter").unwrap_or("0").parse::<i32>()?;
                ensure!(
                    midi == p.pitch
                        && n.attribute("print-object") != Some("no")
                        && scalar("notehead") != Some("none"),
                    "Missing visible pitch {} for source {id}, received {midi}",
                    p.pitch
                );
                for name in ["tie", "tied"] {
                    let has = |kind: &str| {
                        n.descendants().any(|e| {
                            e.has_tag_name(name)
                                && (e.attribute("type") == Some(kind)
                                    || e.attribute("type") == Some("continue"))
                        })
                    };
                    ensure!(
                        has("stop") == (at != p.start) && has("start") == (end != p.end),
                        "Source {id} {name} differs from original {}..{} at {at}..{end}",
                        p.start,
                        p.end
                    );
                }
                intervals.entry(id).or_default().push((at, end));
            }
            origin = high;
        }
        ensure!(
            claimed.is_empty() && intervals.keys().eq(places.keys()),
            "Incomplete voice coverage"
        );
        for (id, mut times) in intervals {
            let p = &places[&id];
            times.sort_unstable();
            ensure!(
                times
                    .iter()
                    .copied()
                    .eq(p.parts.iter().map(|r| (r.start, r.end))),
                "Changed metric values source={id} expected={:?} received={times:?}",
                p.parts
            );
            ensure!(!p.isolated_edges || p.slot > 0 && p.parts.len() == 1,
                "Invalid isolated voice claim at {id}");
            let mut cursor = p.start;
            for (at, end) in times {
                ensure!(at == cursor, "Source {id} expected {cursor} got {at}");
                cursor = end;
            }
            ensure!(
                cursor == p.end,
                "Source {id} expected end {} got {cursor}",
                p.end
            );
        }
        Ok(())
    }
}
