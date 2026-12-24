//! One spelling of an in-bar sounding interval. No pitch, part, neighbour
//! or rest enters the decision. All coordinates use the seed's written grid.
use super::{DIVISIONS, MetricMeasure, MetricTimeline, PlannedSeedOccurrence};
use crate::midi::source_time::{
    WRITTEN_NOTE_VALUES, notation_pulse_duration, supported_notation_meter,
};
use anyhow::{Context, Result, ensure};
use std::ops::Range;

struct Grid {
    pulse: i64,
    compound: bool,
    midpoint: Option<i64>,
    syncopation: bool,
}
impl Grid {
    fn level(&self, x: i64) -> u8 {
        if x == 0 {
            return 0;
        }
        if self.midpoint == Some(x) {
            return 1;
        }
        if x % self.pulse == 0 {
            return 2;
        }
        let mut unit = self.pulse / if self.compound { 3 } else { 2 };
        let mut depth = 3;
        while unit > 0 {
            if x % unit == 0 {
                return depth;
            }
            if unit % 2 != 0 {
                break;
            }
            unit /= 2;
            depth += 1;
        }
        u8::MAX
    }

    fn single(&self, a: i64, b: i64) -> bool {
        if !WRITTEN_NOTE_VALUES.contains(&(b - a)) {
            return false;
        }
        if self.syncopation
            && !self.compound
            && b - a == self.pulse
            && a % self.pulse == self.pulse / 2
            && self.level(a + self.pulse / 2) == 2
        {
            return true;
        }
        let first = self.level(a);
        let mut x = (a / self.pulse + 1) * self.pulse;
        while x < b {
            let at = self.level(x);
            if at < first || (at == first && at != 2) {
                return false;
            }
            x += self.pulse;
        }
        true
    }

    fn write(&self, a: i64, b: i64, origin: i64, out: &mut Vec<Range<i64>>) -> Result<()> {
        if self.single(a, b) {
            out.push(origin + a..origin + b);
            return Ok(());
        }
        let cut = (a + 1..b)
            .min_by_key(|&x| (self.level(x), x))
            .filter(|&x| self.level(x) != u8::MAX)
            .with_context(|| format!("MetricValue: unrepresentable interval {a}..{b}"))?;
        self.write(a, cut, origin, out)?;
        self.write(cut, b, origin, out)
    }
}

fn parts(bar: &MetricMeasure, interval: Range<i64>, syncopation: bool) -> Result<Vec<Range<i64>>> {
    ensure!(
        supported_notation_meter(bar.beats, bar.beat_type)
            && bar.start >= 0
            && bar.start <= interval.start
            && interval.start < interval.end
            && interval.end <= bar.end,
        "MetricValue: invalid measure or span {bar:?} {interval:?}"
    );
    let full = DIVISIONS * 4 * i64::from(bar.beats) / i64::from(bar.beat_type);
    ensure!(
        bar.end - bar.start <= full,
        "MetricValue: overflowing measure"
    );
    // A shortened opening measure is counted back from its first downbeat.
    let origin = if bar.start == 0 && bar.end < full {
        bar.end - full
    } else {
        bar.start
    };
    let grid = Grid {
        pulse: notation_pulse_duration(DIVISIONS, i64::from(bar.beats), i64::from(bar.beat_type)),
        compound: bar.beat_type == 8,
        midpoint: (bar.beats == 4 && bar.beat_type == 4).then_some(full / 2),
        syncopation,
    };
    let mut result = Vec::new();
    grid.write(
        interval.start - origin,
        interval.end - origin,
        origin,
        &mut result,
    )?;
    Ok(result)
}

pub(super) fn metric_note_parts(
    bar: &MetricMeasure,
    interval: Range<i64>,
) -> Result<Vec<Range<i64>>> {
    parts(bar, interval, true)
}

pub(super) fn fragments(
    metric: &MetricTimeline,
    interval: Range<i64>,
) -> Result<Vec<(usize, Range<i64>)>> {
    ensure!(
        metric.divisions == DIVISIONS && !interval.is_empty(),
        "MetricValue: unsupported seed clock or interval"
    );
    let mut at = interval.start;
    let mut result = Vec::new();
    while at < interval.end {
        let ordinal = metric
            .ordinal_at(at)
            .context("MetricValue: start outside score")?;
        let bar = metric
            .measure(ordinal)
            .context("MetricValue: missing bar")?;
        let end = bar.end.min(interval.end);
        result.extend(
            metric_note_parts(&bar, at..end)?
                .into_iter()
                .map(|p| (ordinal, p)),
        );
        at = end;
    }
    Ok(result)
}

// For inferred performances the primary cursor is known only after the
// releases are decided. Spell its chord as a unit before the first XML.
pub(super) fn write_cohorts(
    metric: &MetricTimeline,
    events: Vec<PlannedSeedOccurrence>,
) -> Result<Vec<PlannedSeedOccurrence>> {
    let mut output = Vec::with_capacity(events.len());
    let mut iter = events.into_iter().peekable();
    while let Some(head) = iter.next() {
        if head.pitch.is_none() || head.interval.is_empty() {
            output.push(head);
            continue;
        }
        let mut chord = vec![head];
        while let Some(member) = iter.next_if(|next| next.chord) {
            chord.push(member);
        }
        let start = chord[0].interval.start;
        let end = chord[0].interval.end;
        ensure!(
            chord
                .iter()
                .all(|n| n.interval.start == start && n.interval.end <= end),
            "MetricValue: invalid incoming chord"
        );
        let mut at = start;
        // A shorter release in a shared cursor is a real boundary, unlike
        // an onset in a different voice.
        while at < end {
            let release = chord
                .iter()
                .map(|n| n.interval.end)
                .filter(|&t| t > at)
                .min()
                .context("Missing chord end")?;
            for (_, span) in fragments(metric, at..release)? {
                for (i, n) in chord
                    .iter()
                    .filter(|n| n.interval.end >= span.end)
                    .enumerate()
                {
                    output.push(PlannedSeedOccurrence {
                        interval: span.clone(),
                        chord: i != 0,
                        tie_stop: n.tie_stop || span.start != start,
                        tie_start: n.tie_start || span.end != n.interval.end,
                        ..n.clone()
                    });
                }
            }
            at = release;
        }
    }
    Ok(output)
}

pub(super) fn check_parts(
    bar: &MetricMeasure,
    expected: Range<i64>,
    actual: &[Range<i64>],
) -> Result<()> {
    let planned = metric_note_parts(bar, expected)?;
    ensure!(
        actual == planned,
        "MetricValue: expected {planned:?}, received {actual:?}"
    );
    Ok(())
}
// A shared chord may lose a member while its carrier continues. Replay only
// physical releases in the same chord. A simultaneous attack in another
// traversal, an unrelated tie or a bare fragment boundary is no evidence.
fn chord_releases(planned:&[PlannedSeedOccurrence])->std::collections::BTreeSet<(usize,i64)>{
    let mut cuts=std::collections::BTreeSet::new();
    let mut first=0;
    while first<planned.len(){
        let mut next=first+1;
        while next<planned.len() && planned[next].chord {next+=1;}
        let head=&planned[first];
        let group=&planned[first..next];
        if !head.chord && group.len()>1 && group.iter().all(|n|
            n.course==head.course && n.interval==head.interval && n.source_voice==head.source_voice
            && n.independent==head.independent && n.source.is_some() && n.pitch.is_some())
            && group.iter().any(|n|!n.tie_start) {
            for n in group.iter().filter(|n|n.tie_start) {
                if let Some(id)=n.source && planned[next..].iter().take_while(|r|
                    r.interval.start==n.interval.end && r.course==n.course)
                    .any(|r|r.tie_stop && r.source==Some(id) && r.pitch==n.pitch
                        && r.independent==n.independent && r.source_voice==n.source_voice) {
                    cuts.insert((id,n.interval.end));
                }
            }
        }
        first=next;
    }
    cuts
}

pub(super) fn read_back(
    metric: &MetricTimeline,
    planned: &[PlannedSeedOccurrence],
    receipt: Option<&super::VoicePlanV>,
) -> Result<()> {
    let places = receipt.map(|v| v.read(v.fingerprint())).transpose()?;
    let mut chains = std::collections::BTreeMap::<_, Vec<_>>::new();
    for n in planned {
        if let Some(id) = n.source
            && !n.interval.is_empty()
        {
            let ordinal = metric
                .ordinal_at(n.interval.start)
                .context("Unplaced metric value")?;
            chains
                .entry((ordinal, id))
                .or_default()
                .push(n.interval.clone());
        }
    }
    let releases=if places.is_none(){chord_releases(planned)}else{Default::default()};
    for ((ordinal, id), mut spans) in chains {
        let bar = metric.measure(ordinal).context("Missing written measure")?;
        spans.sort_by_key(|s| s.start);
        let mut segment = spans[0].start..spans.last().context("Missing span")?.end;
        if let Some(places) = places {
            let voice = places.get(&id).context("Unknown source in measure")?;
            // Only the capacity exception has mandatory inner releases.
            if voice.relaxed {
                continue;
            }
            segment = bar.start.max(voice.start)..bar.end.min(voice.end);
        }
        let mut start=segment.start;
        let mut first=0;
        for (i,span) in spans.iter().enumerate(){
            if i+1==spans.len() || releases.contains(&(id,span.end)) {
                let end=if i+1==spans.len(){segment.end}else{span.end};
                check_parts(&bar,start..end,&spans[first..=i])
                    .with_context(|| format!("MetricValue: source={id} measure={ordinal}"))?;
                first=i+1;
                start=end;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/unit/metric_value.rs"]
mod tests;
