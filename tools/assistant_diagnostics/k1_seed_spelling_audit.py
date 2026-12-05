#!/usr/bin/env python3
"""Measure a quintal spelling proposal on sealed Seed bytes with no score writes.

Run with --archive accepted-export.zip --seeds DIR --output NEW_DIR.
DIR must contain the whole sealed documents as <project>.musicxml.
Each seed is checked against the per-project U0Stage seed SHA-256 from the export.
The candidate join only describes recorded #66 operations on the accepted input.
It does not predict #66 planning or final score adoption on different input.
The restricted comparison exchanges a single sharp and flat. Using a recorded
functional target in that comparison is retrospective evidence only.
"""
from argparse import ArgumentParser
from bisect import bisect_right
from collections import Counter, defaultdict
from csv import DictWriter
from dataclasses import dataclass
from hashlib import sha256
import json
from pathlib import Path
from typing import Optional
from xml.etree import ElementTree as ET
from xml.parsers.expat import ParserCreate
from zipfile import ZipFile


NATURAL = dict(zip("CDEFGAB", (0, 2, 4, 5, 7, 9, 11)))
FIFTH = dict(zip("FCGDAEB", range(-1, 6)))
ORDER = "CGDAEBF"
SHARPS = "FCGDAEB"
FLATS = "BEADGCF"
ATTACK_COLUMNS = (
    "project", "key_input", "fifths", "declared_mode", "part", "measure_ordinal",
    "measure_label", "staff", "written_voice", "source_id", "attack_id", "onset_tick",
    "fragment_count", "attack_binding", "midi", "pc", "seed_pitch", "quintal_pitch",
    "predicted_seed_pitch", "quintal_tie", "double_accidental", "eligible", "changed",
    "written_octave_changed", "direction", "next_deltas", "next_source_ids",
    "down_sharp", "down_changed_to_sharp", "possible_down_changed_to_sharp",
    "row66_targets", "row66_projected_seed_differs", "row66_changed_seed_disagrees",
    "natural_spelling_replaced", "restricted_seed_pitch", "restricted_changed",
    "restricted_disposition",
)
Pitch = tuple[str, int, int]
Identity = tuple[int, Optional[int]]
Interval = tuple[int, int]


@dataclass(frozen=True)
class Head:
    origin: Identity
    part: int
    measure: int
    measure_label: str
    staff: str
    voice: str
    interval: Interval
    pitch: Pitch
    tie_start: bool
    tie_stop: bool

    @property
    def track(self):
        return self.part, self.staff, self.voice

    @property
    def midi(self):
        return midi(self.pitch)


def midi(pitch):
    letter, alter, octave = pitch
    return (octave + 1) * 12 + NATURAL[letter] + alter


def signature_pitch(pc, fifths):
    alterations = SHARPS[:fifths] if fifths > 0 else FLATS[:-fifths]
    sign = 1 if fifths > 0 else -1
    return any((base + (sign if staff_letter in alterations else 0)) % 12 == pc
               for staff_letter, base in NATURAL.items())


def quintal_pitch(pitch, fifths):
    value = midi(pitch)
    midpoint = fifths + 2
    lower = midpoint - ((midpoint - 7 * value) % 12)
    upper = lower + 12
    if midpoint - lower == upper - midpoint:
        return pitch, True
    best = min((lower, upper), key=lambda q: abs(q - midpoint))
    letter = ORDER[best % 7]
    alteration = (best - FIFTH[letter]) // 7
    target = letter, alteration, (value - NATURAL[letter] - alteration) // 12 - 1
    if midi(target) != value:
        raise ValueError(f"proposal changed MIDI pitch: {pitch} -> {target}")
    return target, False


def pair(text):
    return tuple(map(int, text.split(":")))


def pitch_tuple(text):
    letter, alter, octave = text.split(":")
    return letter, int(alter), int(octave)


def pitch_label(pitch):
    return ":".join(map(str, pitch))


def xml_note_spans(data):
    parser = ParserCreate()
    starts = []
    spans = []

    def start(name, _attrs):
        if name == "note":
            starts.append(parser.CurrentByteIndex)

    def end(name):
        if name == "note":
            at = parser.CurrentByteIndex
            if not data.startswith(b"</note", at):
                raise ValueError("Seed note has no explicit closing tag")
            spans.append((starts.pop(), data.index(b">", at) + 1))

    parser.StartElementHandler = start
    parser.EndElementHandler = end
    parser.Parse(data, True)
    return iter(spans)


def notes_from_report(report, xml):
    stage, = (line.split("\t") for line in report
              if line.startswith("U0Stage\tseed\tobserved\t"))
    digest = sha256(xml).hexdigest()
    if digest != stage[3]:
        raise ValueError(f"Expected Seed SHA-256 {stage[3]}; found {digest}")
    reference = {}
    for line in report:
        if not line.startswith("U0Seed\t"):
            continue
        _, source, attack, byte_range, ticks, course_staff, xml_staff, pitch, _ = line.split("\t")
        lo, hi = pair(byte_range)
        block = xml[lo:hi]
        if not 0 <= lo < hi <= len(xml) or not block.strip().startswith(b"<note"):
            raise ValueError(f"Invalid Seed journal range {byte_range}")
        span = lo + len(block) - len(block.lstrip()), lo + len(block.rstrip())
        if span in reference:
            raise ValueError(f"Repeated Seed journal range {byte_range}")
        origin = int(source), None if attack == "?" else int(attack)
        reference[span] = origin, pair(ticks), course_staff, xml_staff, pitch_tuple(pitch)
    if len(reference) != int(stage[4]):
        raise ValueError("Seed report head count differs from journal")
    return digest, reference


def seed_heads(xml, reference):
    part, = ET.fromstring(xml).findall("part")
    measures = part.findall("measure")
    key, = part.findall("measure/attributes/key")
    fifths = int(key.findtext("fifths"))
    mode = key.findtext("mode")
    if mode not in {None, "major", "minor"} or not -7 <= fifths <= 7:
        raise ValueError("Unrecognised Seed key signature")
    # build_musicxml emits mode for MIDI-declared keys and initially 0 without
    # mode otherwise; the current opening resolver cannot select fifths == 0.
    key_input = "declared" if mode else "inferred" if fifths else "unresolved_open_zero"
    spans = xml_note_spans(xml)
    heads = []
    divisions = None
    for ordinal, bar in enumerate(measures, 1):
        cursor = previous = 0
        starts = set()
        for element in bar:
            duration = int(element.findtext("duration", "0"))
            if element.tag == "attributes" and element.find("divisions") is not None:
                divisions = int(element.findtext("divisions"))
            elif element.tag == "backup":
                cursor -= duration
            elif element.tag == "forward":
                cursor += duration
            elif element.tag == "note":
                span = next(spans)
                if element.find("chord") is None:
                    previous = cursor
                    cursor += duration
                pitch_el = element.find("pitch")
                if pitch_el is None:
                    continue
                origin, ticks, course_staff, xml_staff, written = reference.pop(span)
                observed = (pitch_el.findtext("step"), int(pitch_el.findtext("alter", "0")),
                            int(pitch_el.findtext("octave")))
                staff = element.findtext("staff", "1")
                voice = element.findtext("voice")
                if (observed != written or staff != xml_staff or staff != course_staff
                        or not voice or previous < 0 or duration != ticks[1] - ticks[0]
                        or not divisions):
                    raise ValueError(f"Seed journal and XML disagree at note span {span}")
                starts.add(ticks[0] - previous)
                ties = {e.attrib["type"] for e in element.findall("tie")}
                heads.append(Head(origin, 1, ordinal, bar.attrib["number"], staff, voice, ticks,
                                  observed, "start" in ties, "stop" in ties))
        if len(starts) > 1:
            raise ValueError(f"Unbound Seed metric origin in physical measure {ordinal}")
    if reference or next(spans, None) is not None:
        raise ValueError("Seed journal and XML inventories disagree")
    return fifths, mode, key_input, heads


def original_attacks(heads):
    by_identity = defaultdict(list)
    for head in heads:
        by_identity[head.origin].append(head)
    attacks = {}
    missing = Counter()
    binding = {}
    for origin, fragments in by_identity.items():
        firsts = [head for head in fragments if not head.tie_stop]
        reason = "bound"
        if len(firsts) != 1:
            reason = "ambiguous_attack_head"
        first = min(firsts or fragments, key=lambda head: head.interval)
        tied = sorted(fragments, key=lambda head: head.interval)
        if reason == "bound" and (len({head.pitch for head in tied}) != 1 or tied[0] != first
                or any(head.tie_stop != (i > 0) or head.tie_start != (i < len(tied) - 1)
                       for i, head in enumerate(tied))
                or any(a.interval[1] != b.interval[0] for a, b in zip(tied, tied[1:]))):
            reason = "incomplete_attack_chain"
        if reason == "bound" and origin[1] is None:
            reason = "missing_attack_id"
        if reason != "bound":
            missing[reason] += 1
        binding[origin] = reason
        attacks[origin] = first
    return attacks, by_identity, binding, missing


def voice_timeline(attacks):
    by_voice = defaultdict(lambda: defaultdict(list))
    for head in attacks.values():
        by_voice[head.track][head.interval[0]].append(head)
    return {voice: (sorted(times), times) for voice, times in by_voice.items()}


def next_direction(attack, timeline, binding):
    times, at_time = timeline[attack.track]
    index = bisect_right(times, attack.interval[0])
    if index == len(times):
        return "none", [], []
    next_attacks = at_time[times[index]]
    deltas = sorted({head.midi - attack.midi for head in next_attacks})
    sources = sorted(str(head.origin[0]) for head in next_attacks)
    if binding[attack.origin] != "bound" or any(binding[head.origin] != "bound" for head in next_attacks):
        return "unknown_attack_binding", deltas, sources
    directions = {1: "semitone_up", -1: "semitone_down"}
    if len(deltas) > 1:
        direction = "ambiguous_chord"
    else:
        direction = directions.get(deltas[0], "other")
    return direction, deltas, sources


def old_candidates(report):
    output = defaultdict(list)
    unbound = Counter()
    stages = []
    for line in report:
        if line.startswith("U0Stage\t#66\t"):
            stages.append(line.split("\t")[2])
        if not line.startswith("U0Candidate\t#66\t"):
            continue
        fields = line.split("\t")
        family, target, recorded = fields[2], pitch_tuple(fields[4]), fields[12] == "true"
        if fields[5] != "bound":
            unbound[(family, recorded)] += 1
            continue
        origin = int(fields[6]), int(fields[7])
        output[origin].append((family, target, recorded))
    if len(stages) != 1:
        raise ValueError("The accepted report must expose one #66 stage")
    return stages[0], output, unbound


def mixed_sites(heads, proposed):
    by_site = defaultdict(set)
    for head in heads:
        step, alter, _ = proposed.get(head.origin, head.pitch)
        by_site[(head.part, head.measure, head.staff, head.midi % 12)].add((step, alter))
    return {site for site, spellings in by_site.items() if len(spellings) > 1}


def restricted_projection(incumbent, proposed, direction, next_deltas, recorded_targets):
    if incumbent == proposed:
        return incumbent, "unchanged"
    if abs(incumbent[1]) != 1 or proposed[1] != -incumbent[1]:
        return incumbent, "outside_single_accidental_exchange"
    if proposed[1] > 0 and -1 in next_deltas:
        if recorded_targets == {proposed}:
            return proposed, "recorded_function_agrees"
        if direction == "semitone_down":
            return incumbent, "descending_without_function_agreement"
        return incumbent, "descending_direction_unresolved"
    return proposed, "single_accidental_exchange"


def audit_project(project, report, xml):
    digest, reference = notes_from_report(report, xml)
    fifths, mode, key_input, heads = seed_heads(xml, reference)
    attacks, fragments, binding, open_bindings = original_attacks(heads)
    timeline = voice_timeline(attacks)
    stage, writer, unbound_operations = old_candidates(report)
    projected = {}
    restricted = {}
    old_by_family = Counter()
    same_as_target_by_family = Counter()
    remaining_by_family = Counter()
    changed_disagreement_by_family = Counter()
    restricted_matches_by_family = Counter()
    restricted_disagreement_by_family = Counter()
    rows = []
    counts = Counter()
    for origin, first in sorted(attacks.items(), key=lambda item: (item[0][0], item[0][1] or -1)):
        accepted_targets = writer.get(origin, [])
        for family, _target, recorded in accepted_targets:
            old_by_family[family] += int(recorded)
        if signature_pitch(first.midi % 12, fifths):
            continue
        proposal, tie = quintal_pitch(first.pitch, fifths)
        double = abs(proposal[1]) > 1
        eligible = key_input != "unresolved_open_zero" and binding[origin] == "bound" and not tie and not double
        potential = proposal if eligible else first.pitch
        projected[origin] = potential
        changed = potential != first.pitch
        direction, next_deltas, next_sources = next_direction(first, timeline, binding)
        octave_changed = changed and potential[2] != first.pitch[2]
        natural_replaced = changed and first.pitch[1] == 0
        recorded_targets = {target for _, target, recorded in accepted_targets if recorded}
        restricted_pitch, restricted_disposition = restricted_projection(
            first.pitch, potential, direction, next_deltas, recorded_targets,
        )
        restricted[origin] = restricted_pitch
        restricted_changed = restricted_pitch != first.pitch
        down_sharp = direction == "semitone_down" and proposal[1] > 0
        down_changed_to_sharp = down_sharp and changed
        possible_down_changed_to_sharp = (
            direction in {"ambiguous_chord", "unknown_attack_binding"}
            and -1 in next_deltas and changed and proposal[1] > 0
        )
        conflicts = set()
        for family, target, recorded in accepted_targets:
            if recorded and restricted_changed:
                if restricted_pitch == target:
                    restricted_matches_by_family[family] += 1
                else:
                    restricted_disagreement_by_family[family] += 1
            if recorded and changed and potential == target:
                same_as_target_by_family[family] += 1
            if recorded and potential != target:
                conflicts.add(family)
                remaining_by_family[family] += 1
                if changed:
                    changed_disagreement_by_family[family] += 1
        counts.update(["foreign", *[name for name, value in {
            "missing_attack_id": origin[1] is None,
            "changed": changed, "tie": tie, "double": double, "down_sharp": down_sharp,
            "written_octave_changed": octave_changed,
            "natural_spelling_replaced": natural_replaced,
            "restricted_changed": restricted_changed,
            "restricted_written_octave_changed": restricted_changed and restricted_pitch[2] != first.pitch[2],
            "restricted_recorded_function_agrees": restricted_disposition == "recorded_function_agrees",
            "down_changed_to_sharp": down_changed_to_sharp,
            "possible_down_changed_to_sharp": possible_down_changed_to_sharp,
            "conflict_with_recorded_target": bool(conflicts),
            "changed_and_conflict_with_recorded_target": changed and bool(conflicts),
            "direction_ambiguous_chord": direction == "ambiguous_chord",
            "direction_unknown_attack_binding": direction == "unknown_attack_binding",
        }.items() if value]])
        rows.append({
            "project": project, "key_input": key_input, "fifths": fifths, "declared_mode": mode or "",
            "part": first.part, "measure_ordinal": first.measure, "measure_label": first.measure_label,
            "staff": first.staff, "written_voice": first.voice, "source_id": origin[0], "attack_id": origin[1],
            "onset_tick": first.interval[0], "fragment_count": len(fragments[origin]),
            "attack_binding": binding[origin],
            "midi": first.midi, "pc": first.midi % 12, "seed_pitch": pitch_label(first.pitch),
            "quintal_pitch": pitch_label(proposal), "predicted_seed_pitch": pitch_label(potential),
            "quintal_tie": tie, "double_accidental": double, "eligible": eligible,
            "changed": changed, "written_octave_changed": octave_changed,
            "direction": direction, "next_deltas": ",".join(map(str, next_deltas)),
            "next_source_ids": ",".join(next_sources), "down_sharp": down_sharp,
            "down_changed_to_sharp": down_changed_to_sharp,
            "possible_down_changed_to_sharp": possible_down_changed_to_sharp,
            "row66_targets": ",".join(f"{f}/{pitch_label(p)}/{str(w).lower()}" for f, p, w in accepted_targets),
            "row66_projected_seed_differs": ",".join(sorted(conflicts)),
            "row66_changed_seed_disagrees": ",".join(sorted(conflicts)) if changed else "",
            "natural_spelling_replaced": natural_replaced,
            "restricted_seed_pitch": pitch_label(restricted_pitch),
            "restricted_changed": restricted_changed,
            "restricted_disposition": restricted_disposition,
        })
    base_mixed = mixed_sites(heads, {})
    new_mixed = mixed_sites(heads, projected)
    restricted_new_mixed = mixed_sites(heads, restricted) - base_mixed
    unmatched = set(writer) - set(attacks)
    summary = {
        "seed_sha256": digest, "key_input": key_input, "fifths": fifths, "mode": mode,
        "original_attacks": len(attacks), "pitched_seed_fragments": len(heads),
        "attack_binding_limits": dict(open_bindings),
        "mixed_sites_before": len(base_mixed), "mixed_sites_after": len(new_mixed),
        "new_mixed_sites": sorted(new_mixed - base_mixed),
        "new_mixed_measures": len({site[:2] for site in new_mixed - base_mixed}),
        "restricted_new_mixed_sites": sorted(restricted_new_mixed),
        "restricted_new_mixed_measures": len({site[:2] for site in restricted_new_mixed}),
        "row66_stage": stage, "row66_operations": dict(old_by_family),
        "row66_would_match_earlier_fixed_targets": dict(same_as_target_by_family),
        "row66_continuing_fixed_targets": dict(remaining_by_family),
        "row66_changed_seed_disagrees": dict(changed_disagreement_by_family),
        "restricted_row66_would_match_earlier_fixed_targets": dict(restricted_matches_by_family),
        "restricted_row66_changed_seed_disagrees": dict(restricted_disagreement_by_family),
        "row66_unbound_candidates": sum(unbound_operations.values()),
        "row66_unmatched_identities": sorted(unmatched),
        **counts,
    }
    return rows, summary


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path)
    parser.add_argument("--seeds", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    arguments = parser.parse_args()
    rows = []
    summaries = {}
    with ZipFile(arguments.archive) as archive:
        manifest = json.loads(archive.read("corpus_run_manifest.json"))
        for item in manifest["projects"]:
            name = item["project"]
            if not name or any(character in name for character in "/\\:") or name in {".", ".."} or name in summaries:
                raise ValueError(f"Invalid or repeated project name: {name!r}")
            report = archive.read(item["result_file"]).decode("utf-8-sig").splitlines()
            xml = (arguments.seeds / (name + ".musicxml")).read_bytes()
            project_rows, summary = audit_project(name, report, xml)
            rows.extend(project_rows)
            summaries[name] = summary
    arguments.output.mkdir()
    with (arguments.output / "k1-0-attacks.tsv").open("w", encoding="utf-8", newline="") as file:
        writer = DictWriter(file, ATTACK_COLUMNS, delimiter="\t")
        writer.writeheader()
        writer.writerows(rows)
    payload = {
        "archive_sha256": sha256(arguments.archive.read_bytes()).hexdigest(),
        "direction_scope": "next distinct Seed onset of the same serialized (part,staff,voice); differing chord deltas stay open",
        "mixed_scope": "physical Seed measure/staff/pitch class, including written tie fragments",
        "row66_scope": "accepted original operations only; recomputation on changed input is outside this audit",
        "restricted_scope": "single sharp/flat exchange; recorded same target resolves a descending-sharp objection in this retrospective comparison only",
        "projects": summaries,
    }
    (arguments.output / "k1-0-summary.json").write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n",
                                                       encoding="utf-8")


if __name__ == "__main__":
    main()
