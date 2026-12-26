//! Transport the seed's places by source identity. The technical freeze lanes,
//! presentation roles, printed rests and old display labels do not allocate
//! voices here. All evidence is checked before a plan can be returned.
use super::*;
use crate::midi_seed::ExactVoicePlace;
use std::collections::{BTreeMap, BTreeSet};

type Places = BTreeMap<usize, ExactVoicePlace>;

fn invalid(detail: impl std::fmt::Display) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("EarlyVoiceBinding: {detail}"),
    )
}

fn check_fragment(
    places: &Places,
    source: usize,
    staff: u8,
    voice: usize,
    pitch: i32,
) -> io::Result<()> {
    let place = places
        .get(&source)
        .ok_or_else(|| invalid(format!("foreign source {source}")))?;
    if (place.staff, place.voice, place.pitch) != (staff, voice, pitch) {
        return Err(invalid(format!(
            "source={source} expected={place:?} received=({staff},{voice},{pitch})"
        )));
    }
    Ok(())
}

#[derive(Default)]
struct Groups {
    channels: BTreeMap<(u8, usize, usize), usize>,
}
impl Groups {
    fn observe(&mut self, group: (u8, usize, usize), voice: usize) -> io::Result<()> {
        if let Some(first) = self.channels.insert(group, voice)
            && first != voice
        {
            return Err(invalid(format!(
                "group {group:?} spans voices {first} and {voice}"
            )));
        }
        Ok(())
    }
}

fn check_places(places: &Places, channels: &BTreeMap<usize, usize>) -> io::Result<()> {
    if places.is_empty() || places.keys().ne(channels.keys()) {
        return Err(invalid("incomplete attack coverage"));
    }
    let mut owners = BTreeMap::new();
    let mut labels = BTreeMap::new();
    for (&source, p) in places {
        let c = channels[&source];
        if p.start >= p.end
            || !matches!(p.staff, 1 | 2)
            || !(1..=8).contains(&p.voice)
            || p.voice != usize::from(p.staff) + 2 * usize::from(p.slot)
            || c != p.voice
            || owners.insert(c, p.voice).is_some_and(|v| v != p.voice)
            || labels.insert(p.voice, c).is_some_and(|other| other != c)
        {
            return Err(invalid(format!(
                "not an injective transport at source {source}"
            )));
        }
    }
    Ok(())
}

impl FrozenSerializationVoiceChannelPlan {
    pub(crate) fn from_early_voices(
        canonical: &CanonicalFinalChordStructuralPlan,
        attacks: &[FrozenVoiceAttackEvidenceRow],
        places: &Places,
        beams: &ActualSourceBeamBindingObservation,
        report: &mut String,
    ) -> io::Result<(Self, FrozenSerializedVoicePlan)> {
        if !canonical.voice_free_evidence_sufficiency_green() || !canonical.is_bound() {
            return Err(invalid("missing sealed canonical plan"));
        }
        let written = canonical
            .written_projection
            .as_ref()
            .ok_or_else(|| invalid("missing written projection"))?;
        let mut ids = BTreeMap::new();
        let mut attacks_seen = BTreeSet::new();
        let mut source_to_channel = BTreeMap::new();
        let mut source_to_role = BTreeMap::new();
        let mut channel_to_role = BTreeMap::new();
        let mut signature = String::from("ETUSCHLOPF_EARLY_VOICES_V1\n");
        for a in attacks {
            let id = a.source_event_id;
            let p = places
                .get(&id)
                .ok_or_else(|| invalid(format!("unplanned attack {id}")))?;
            if ids.insert(id, a.attack_id).is_some()
                || !attacks_seen.insert(a.attack_id)
                || a.technical_lane != usize::from(p.slot) + 1
                || (a.staff, a.absolute_start, a.absolute_end) != (p.staff, p.start, p.end)
            {
                return Err(invalid(format!(
                    "attack {id} expected={p:?} received={a:?}"
                )));
            }
            source_to_channel.insert(id, p.voice);
            let lane = 1 + (p.voice.saturating_sub(1) / 2);
            let role = final_chord_default_presentation_role(p.staff, lane)?;
            source_to_role.insert(id, role);
            channel_to_role.insert(p.voice, role);
        }
        check_places(places, &source_to_channel)?;
        for (id, p) in places {
            let _ = writeln!(
                signature,
                "{}|{}|{}|{}|{}|{}|{}",
                id, ids[id], p.staff, p.voice, p.pitch, p.start, p.end
            );
        }
        let mut fragments = BTreeMap::new();
        for row in canonical.source_locators.iter() {
            let id = row.source_event_id;
            if ids.get(&id) != Some(&row.attack_id)
                || fragments.insert(row.fragment_id, id).is_some()
            {
                return Err(invalid(format!("foreign fragment {}", row.fragment_id)));
            }
            let p = &places[&id];
            if row.staff.parse::<u8>().ok() != Some(p.staff) || row.pitch_midi != p.pitch {
                return Err(invalid(format!(
                    "original fragment {} source={id} staff={} pitch={} expected={p:?}",
                    row.fragment_id, row.staff, row.pitch_midi
                )));
            }
        }
        let mut written_sources = BTreeSet::new();
        let mut chords = BTreeMap::new();
        let doc = roxmltree::Document::parse(&written.xml).map_err(invalid)?;
        let notes = doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .map(|n| (n.range().start, n))
            .collect::<BTreeMap<_, _>>();
        for row in written.occurrences.iter() {
            let id = row.source_event_id;
            if ids.get(&id) != Some(&row.attack_id)
                || fragments.get(&row.fragment_id) != Some(&id)
                || row.is_grace
            {
                return Err(invalid(format!(
                    "foreign projected fragment {}",
                    row.fragment_id
                )));
            }
            let n = notes
                .get(&row.projected_note_start)
                .ok_or_else(|| invalid("unbound written occurrence"))?;
            let voice = n
                .children()
                .find(|c| c.has_tag_name("voice"))
                .and_then(|c| c.text())
                .and_then(|s| s.trim().parse::<usize>().ok())
                .ok_or_else(|| invalid("missing projected voice"))?;
            check_fragment(places, id, row.staff, voice, row.pitch_midi)?;
            if chords
                .insert(row.chord_anchor_start, voice)
                .is_some_and(|x| x != voice)
            {
                return Err(invalid(format!("chord crosses voices at source {id}")));
            }
            written_sources.insert(id);
        }
        if written_sources.iter().ne(places.keys()) {
            return Err(invalid("incomplete written evidence"));
        }
        let mut groups = Groups::default();
        for row in beams
            .graph_received_occurrences(canonical)
            .map_err(invalid)?
        {
            if ids.get(&row.source) != Some(&row.attack)
                || fragments.get(&row.fragment) != Some(&row.source)
            {
                return Err(invalid("foreign beam occurrence"));
            }
            for (level, group, _) in &row.levels {
                if let Some((batch, index)) = group {
                    groups.observe((*level, *batch, *index), places[&row.source].voice)?;
                }
            }
        }
        let channel_count = channel_to_role.len();
        let channels = Self {
            authority_bound: true,
            source_to_channel,
            source_to_role,
            channel_to_role,
            channel_count,
            semantic_fingerprint_fnv64: fingerprint(&signature),
            consumer_allocation: ChannelConsumerAllocation::BoundEarlyVoices,
            label_continuation: None,
        };
        let mut voices = bind_musicxml_voice_labels(&channels, &[])?;
        voices.isolated_sources = places.iter().filter_map(|(&s, p)| p.isolated_edges.then_some(s)).collect();
        for (&source, p) in places {
            if voices.label_for_source(source) != Some(p.voice.to_string().as_str()) {
                return Err(invalid(format!("label changed for source {source}")));
            }
        }
        channels.require_consumer_admission(canonical, &voices)?;
        let line = format!(
            "EarlyVoiceBinding: sources={} written={} channels={} beam_groups={} remapped=0",
            places.len(),
            written.occurrences.len(),
            channel_count,
            groups.channels.len()
        );
        eprintln!("{line}");
        let _ = writeln!(report, "{line}");
        Ok((channels, voices))
    }
}

/// Geschriebene Stimme je Anfang des Notenelements und je Takt und Stimme die
/// Zeitspannen der Pausen.
type WrittenVoices = (BTreeMap<usize, usize>, BTreeMap<(usize, usize), Vec<(i64, i64)>>);

fn written_voices(xml: &str) -> io::Result<WrittenVoices> {
    let doc = roxmltree::Document::parse(xml).map_err(invalid)?;
    let mut labels = BTreeMap::new();
    let mut rests = BTreeMap::<_, Vec<_>>::new();
    let field = |n: &roxmltree::Node<'_, '_>, name| {
        let child = n.children().find(|c| c.has_tag_name(name))?;
        child.text()?.trim().parse::<i64>().ok()
    };
    for measure in doc.descendants().filter(|n| n.has_tag_name("measure")) {
        let number = measure
            .attribute("number")
            .and_then(|n| n.parse::<usize>().ok())
            .ok_or_else(|| invalid("missing measure number"))?;
        let mut at = 0;
        for n in measure.children().filter(roxmltree::Node::is_element) {
            let len = field(&n, "duration").unwrap_or(0);
            match n.tag_name().name() {
                "backup" => at -= len,
                "forward" => at += len,
                "note" => {
                    let voice = field(&n, "voice")
                        .and_then(|v| usize::try_from(v).ok())
                        .ok_or_else(|| invalid("missing written voice"))?;
                    labels.insert(n.range().start, voice);
                    if n.children().any(|c| c.has_tag_name("rest")) {
                        rests.entry((number, voice)).or_default().push((at, at + len));
                    }
                    if !n.children().any(|c| c.has_tag_name("chord")) {
                        at += len;
                    }
                }
                _ => {}
            }
        }
    }
    Ok((labels, rests))
}

impl FrozenSerializedVoicePlan {
    /// Eine Balkengruppe des ersten Plans bleibt samt den Pausen zwischen ihren
    /// Noten in einer Stimme, ein Vorschlag in der Stimme seiner Hauptnote.
    pub(crate) fn check_written_groups(
        &self,
        canonical: &CanonicalFinalChordStructuralPlan,
        beams: &ActualSourceBeamBindingObservation,
    ) -> io::Result<()> {
        let written = canonical
            .written_projection
            .as_ref()
            .ok_or_else(|| invalid("missing written projection"))?;
        let (labels, rests) = written_voices(&written.xml)?;
        let voice = |row: &FinalChordWrittenOccurrence| labels.get(&row.projected_note_start);
        let by_fragment = written
            .occurrences
            .iter()
            .map(|row| (row.fragment_id, row))
            .collect::<BTreeMap<_, _>>();
        let mut groups = BTreeMap::<_, Vec<&FinalChordWrittenOccurrence>>::new();
        for row in beams
            .graph_received_occurrences(canonical)
            .map_err(invalid)?
        {
            let Some(&note) = by_fragment.get(&row.fragment) else {
                continue;
            };
            for (level, group, _) in &row.levels {
                if let Some(group) = group {
                    groups.entry((*level, *group)).or_default().push(note);
                }
            }
        }
        for notes in groups.values() {
            let label = self.label_for_source(notes[0].source_event_id);
            if notes
                .iter()
                .any(|n| self.label_for_source(n.source_event_id) != label)
            {
                return Err(invalid(format!("beam group torn in measure {}", notes[0].measure)));
            }
            let Some(&own) = voice(notes[0]) else {
                continue;
            };
            if label == Some(own.to_string().as_str()) {
                continue;
            }
            let from = notes.iter().map(|n| n.onset).min();
            let to = notes.iter().map(|n| n.onset).max();
            if let (Some(from), Some(to), Some(rests)) =
                (from, to, rests.get(&(notes[0].measure, own)))
                && rests.iter().any(|&(at, end)| from < end && at < to)
            {
                return Err(invalid(format!("rest left its beam in measure {}", notes[0].measure)));
            }
        }
        for grace in written.occurrences.iter().filter(|row| row.is_grace) {
            let label = self.label_for_source(grace.source_event_id);
            let host = written.occurrences.iter().find(|row| {
                !row.is_grace
                    && (row.measure, row.onset, voice(row))
                        == (grace.measure, grace.onset, voice(grace))
            });
            if host.is_some_and(|row| self.label_for_source(row.source_event_id) != label) {
                return Err(invalid(format!("grace left its note in measure {}", grace.measure)));
            }
        }
        Ok(())
    }
}

impl FrozenSerializationVoiceChannelPlan {
    /// Übernimmt die Stimmen, die der erste Stimmenplan bereits geschrieben
    /// hat. Sie gelten nur vollständig: Jeder Anschlag steht mit allen seinen
    /// geschriebenen Teilen in einer Stimme seines Systems, Akkorde und harte
    /// Bindungen kreuzen keine Stimme, keine Stimme trägt zwei gleichzeitige
    /// Einträge oder Pausen vor ihrem Eintritt. Pausen und Balken bleiben so
    /// bei ihren Noten.
    pub(crate) fn from_written_voices(
        canonical: &CanonicalFinalChordStructuralPlan,
        attacks: &[FrozenVoiceAttackEvidenceRow],
    ) -> io::Result<(Self, FrozenSerializedVoicePlan)> {
        if !canonical.voice_free_evidence_sufficiency_green() || !canonical.is_bound() {
            return Err(invalid("missing sealed canonical plan"));
        }
        if canonical.actions.iter().any(|action| {
            action.representation_role == FinalChordRepresentationRole::IndependentAuxiliaryFragment
        }) {
            return Err(invalid("auxiliary fragment needs its own role"));
        }
        let written = canonical
            .written_projection
            .as_ref()
            .ok_or_else(|| invalid("missing written projection"))?;
        let (labels, rests) = written_voices(&written.xml)?;
        let mut source_to_channel = BTreeMap::new();
        let mut chords = BTreeMap::new();
        let mut taken = BTreeMap::<(usize, usize), Vec<&FinalChordWrittenOccurrence>>::new();
        for row in written.occurrences.iter() {
            let id = row.source_event_id;
            let voice = *labels
                .get(&row.projected_note_start)
                .ok_or_else(|| invalid(format!("missing written voice at source {id}")))?;
            if !(1..=8).contains(&voice) || voice % 2 != usize::from(row.staff) % 2 {
                return Err(invalid(format!("voice {voice} outside staff {}", row.staff)));
            }
            if source_to_channel.insert(id, voice).is_some_and(|v| v != voice) {
                return Err(invalid(format!("source {id} spans two voices")));
            }
            if chords.insert(row.chord_anchor_start, voice).is_some_and(|v| v != voice) {
                return Err(invalid(format!("chord crosses voices at source {id}")));
            }
            let lane = taken.entry((row.measure, voice)).or_default();
            if let Some(other) = lane.iter().find(|other| {
                row.written_interval().overlaps(other.written_interval())
                    && !row.shares_projected_chord(other)
            }) {
                return Err(invalid(format!(
                    "voice {voice} holds sources {} and {id} at once in measure {}",
                    other.source_event_id, row.measure
                )));
            }
            lane.push(row);
        }
        // Vor ihrem ersten Ton ist eine Stimme noch nicht eingetreten. Pausen, die sie
        // dort neben einer klingenden Stimme desselben Systems trägt, gehören nicht zu
        // ihr, und der Plan belegt seine Stimmen dann nicht vollständig.
        if let Some((measure, voice)) = rests.keys().find(|&&(measure, voice)| {
            !taken.keys().any(|&(m, v)| v == voice && m <= measure)
                && taken.keys().any(|&(m, v)| m == measure && v % 2 == voice % 2)
        }) {
            return Err(invalid(format!(
                "voice {voice} rests before its entry in measure {measure}"
            )));
        }
        let attack_staff = attacks
            .iter()
            .map(|a| (a.source_event_id, a.staff))
            .collect::<BTreeMap<_, _>>();
        if attack_staff.len() != attacks.len() || attack_staff.keys().ne(source_to_channel.keys()) {
            return Err(invalid("incomplete attack coverage"));
        }
        let fragments = canonical
            .source_locators
            .iter()
            .map(|row| (row.fragment_id, row.source_event_id))
            .collect::<BTreeMap<_, _>>();
        for edge in canonical.hard_same_edges.iter() {
            let ends = [edge.left_fragment_id, edge.right_fragment_id]
                .map(|f| fragments.get(&f).and_then(|s| source_to_channel.get(s)));
            if ends[0].is_none() || ends[0] != ends[1] {
                return Err(invalid("hard binding crosses voices"));
            }
        }
        let mut source_to_role = BTreeMap::new();
        let mut channel_to_role = BTreeMap::new();
        let mut signature = String::from("ETUSCHLOPF_WRITTEN_VOICES_V1\n");
        for (&id, &voice) in &source_to_channel {
            let staff = attack_staff[&id];
            if voice % 2 != usize::from(staff) % 2 {
                return Err(invalid(format!("source {id} left its staff")));
            }
            let role = final_chord_default_presentation_role(staff, voice.div_ceil(2))?;
            source_to_role.insert(id, role);
            channel_to_role.insert(voice, role);
            let _ = writeln!(signature, "{id}|{staff}|{voice}");
        }
        let channels = Self {
            authority_bound: true,
            source_to_channel,
            source_to_role,
            channel_count: channel_to_role.len(),
            channel_to_role,
            semantic_fingerprint_fnv64: fingerprint(&signature),
            consumer_allocation: ChannelConsumerAllocation::BoundEarlyVoices,
            label_continuation: None,
        };
        let voices = bind_musicxml_voice_labels(&channels, &[])?;
        channels.require_consumer_admission(canonical, &voices)?;
        Ok((channels, voices))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/beam_voice_places.rs"]
mod tests;
