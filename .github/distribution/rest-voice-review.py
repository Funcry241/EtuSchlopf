"""Review a rest voice experiment against its native score and SVG scene."""

import argparse
from bisect import bisect_left
from collections import Counter
from copy import deepcopy
from importlib.util import module_from_spec, spec_from_file_location
import json
from math import inf, sqrt
from pathlib import Path
from xml.etree import ElementTree as ET

import fitz


SVG = "http://www.w3.org/2000/svg"
ET.register_namespace("", SVG)
ET.register_namespace("xlink", "http://www.w3.org/1999/xlink")
ZOOM = 12
CONTEXT_CLASSES = {
    "Note": {"Note"},
    "Stem": {"Stem"},
    "Beam": {"Beam"},
    "Tie": {"Tie", "TieSegment"},
    "Slur": {"Slur", "SlurSegment"},
    "Hook": {"Hook"},
    "LedgerLine": {"LedgerLine", "LedgerLines"},
    "Rest": {"Rest"},
}


def score_probe():
    source = Path(__file__).with_name("rest-score-probe.py")
    spec = spec_from_file_location("rest_score_probe", source)
    module = module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


probe = score_probe()


def class_name(node):
    return node.get("class", "").split()


def isolate(node, keep):
    if keep(node):
        return deepcopy(node)
    children = [value for child in node if (value := isolate(child, keep)) is not None]
    if not children and node.tag != f"{{{SVG}}}svg":
        return None
    branch = ET.Element(node.tag, node.attrib)
    branch.extend(children)
    return branch


def strip_ink(node, remove):
    for child in list(node):
        if remove(child):
            node.remove(child)
        else:
            strip_ink(child, remove)


def svg_document(root):
    return fitz.open(stream=ET.tostring(root, encoding="utf-8"), filetype="svg")


def pixels(page, clip):
    raster = page.get_pixmap(matrix=fitz.Matrix(ZOOM, ZOOM), clip=clip, alpha=True)
    samples = raster.samples
    rows = {}
    for row in range(raster.height):
        line = samples[row * raster.stride:(row + 1) * raster.stride]
        xs = []
        for x, (red, green, blue, alpha) in enumerate(zip(line[::4], line[1::4], line[2::4], line[3::4])):
            # MuPDF supplies premultiplied RGBA. White paper has R=G=B=A.
            if alpha > 127 and min(red, green, blue) < alpha * 0.95:
                xs.append(x + raster.x)
        if xs:
            rows[row + raster.y] = xs
    return rows


def closest_pixels(own, foreign):
    best = inf
    pair = None
    for y, xs in own.items():
        for other_y, other_xs in foreign.items():
            dy2 = (y - other_y) ** 2
            if dy2 >= best:
                continue
            for x in xs:
                pos = bisect_left(other_xs, x)
                for other_x in other_xs[max(0, pos - 1):pos + 1]:
                    squared = dy2 + (x - other_x) ** 2
                    if squared < best:
                        best, pair = squared, ((x, y), (other_x, other_y))
    return sqrt(best), pair


def marker(node, colour):
    fill = node.get("fill", "").lower()
    return "Rest" in class_name(node) and fill == colour


def contact_classes(root, pixel):
    x, y = pixel
    clip = fitz.Rect((x - 1) / ZOOM, (y - 1) / ZOOM, (x + 2) / ZOOM, (y + 2) / ZOOM)
    names = []
    for kind, aliases in CONTEXT_CLASSES.items():
        filtered = isolate(root, lambda n: aliases.intersection(class_name(n)) or n.tag == f"{{{SVG}}}defs")
        with svg_document(filtered) as doc:
            if x in pixels(doc[0], clip).get(y, []):
                names.append(kind)
    return names


def measure_rests(svg_path):
    root = ET.parse(svg_path).getroot()
    with fitz.open(svg_path) as full:
        shapes = full[0].get_drawings()
        result = {}
        for kind, colour in probe.COLORS.items():
            colour_text = "#" + colour.hex()
            matches = [n for n in root.iter() if marker(n, colour_text)]
            if len(matches) != 1:
                raise ValueError(f"Expected unique SVG marker {colour_text} in {svg_path.name}")
            boxes = [d["rect"] for d in shapes if probe.rgb(d.get("fill")) == colour]
            if len(boxes) != 1:
                raise ValueError(f"Expected one contour for {kind} in {svg_path.name}")
            boundary = boxes[0]
            x = (boundary.x0 + boundary.x1) / 2
            middle, spacing = probe.bass_middle(full[0], x)
            groups = probe.staff_centers(full[0], x)
            if len(groups) > 2:
                next_middle, next_space = groups[2]
                cutoff = next_middle - 2.05 * next_space
            else:
                cutoff = full[0].rect.y1
            clip = (boundary + (-1.5 * spacing, -1.5 * spacing, 1.5 * spacing, 1.5 * spacing)) & full[0].rect
            target = isolate(root, lambda n: marker(n, colour_text) or n.tag == f"{{{SVG}}}defs")
            foreign = deepcopy(root)
            strip_ink(foreign, lambda n: "StaffLines" in class_name(n) or marker(n, colour_text))
            with svg_document(target) as a, svg_document(foreign) as b:
                own_pixels = pixels(a[0], clip)
                foreign_pixels = pixels(b[0], clip)
            if not own_pixels:
                raise ValueError(f"Isolated rest mask is empty: {kind}")
            distance, pair = closest_pixels(own_pixels, foreign_pixels)
            result[kind] = {
                "inside_probe_window": pair is not None,
                "sampled_gap_in_staff_spaces": round(distance / (ZOOM * spacing), 4) if pair else None,
                "raster_step_in_staff_spaces": round(1 / (ZOOM * spacing), 4),
                "staff_mid_y": round(middle, 4),
                "first_system_end_y": round(cutoff, 4),
                "nearest_sample_xy_points": [[round(i / ZOOM, 3) for i in xy] for xy in pair] if pair else None,
                "nearest_svg_classes": contact_classes(foreign, pair[1]) if pair else [],
            }
        return result


def class_geometry(path, cutoff):
    root = ET.parse(path).getroot()
    result = {}
    for kind, aliases in CONTEXT_CLASSES.items():
        filtered = isolate(root, lambda n: aliases.intersection(class_name(n)) or n.tag == f"{{{SVG}}}defs")
        with svg_document(filtered) as doc:
            result[kind] = Counter(
                repr((d["type"], d["items"])) for d in doc[0].get_drawings()
                if 0 <= d["rect"].y0 < d["rect"].y1 < cutoff
            )
    return result


def written_scope(path, ordinal, own_voice):
    bars = ET.parse(path).findall("./part/measure")
    result = {}
    for bar in bars[max(0, ordinal - 2):ordinal + 1]:
        bass = [(tick, n) for tick, n in probe.onsets(bar) if n.findtext("staff") == "2"]
        lanes = {}
        for voice in ("2", own_voice):
            lanes[voice] = [
                [tick, n.findtext("duration"),
                 [n.findtext("pitch/step"), n.findtext("pitch/alter"), n.findtext("pitch/octave")],
                 [tie.get("type") for tie in n.findall("tie")]]
                for tick, n in bass if n.findtext("voice") == voice and n.find("pitch") is not None
            ]
        result[bar.get("number")] = lanes
    return result


def native_scope(baseline, changed, ordinal):
    a, b = (ET.parse(path) for path in (baseline, changed))
    measure_a, rests_a = probe.native_targets(a, ordinal)
    measure_b, rests_b = probe.native_targets(b, ordinal)
    old_voice = rests_a["quarter"][0]
    new_voice = rests_b["quarter"][0]
    nodes = measure_b.findall("voice")
    first, second = nodes[new_voice - 1], nodes[old_voice - 1]
    measure_b[:] = [second if n is first else first if n is second else n for n in measure_b]
    if ET.tostring(a.getroot()) != ET.tostring(b.getroot()):
        raise ValueError("Native score differs beyond the selected voice swap")
    return {
        "rest_voice_before": old_voice,
        "rest_voice_after": new_voice,
        "other_voice_chords": len(measure_a.findall("voice")[new_voice - 1].findall("Chord")),
        "changed_measure_count": 1,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case", type=Path)
    parser.add_argument("musicxml", type=Path)
    parser.add_argument("--measure", type=int, required=True)
    parser.add_argument("--voice", required=True)
    args = parser.parse_args()
    before, after = (args.case / f"{stem}.svg" for stem in ("native-baseline", "swap-native-voices"))
    base, changed = measure_rests(before), measure_rests(after)
    cut_a = base["quarter"]["first_system_end_y"]
    cut_b = changed["quarter"]["first_system_end_y"]
    a, b = class_geometry(before, cut_a), class_geometry(after, cut_b)
    details = {
        "written_scope": written_scope(args.musicxml, args.measure, args.voice),
        "native_scope": native_scope(before.with_suffix(".mscx"), after.with_suffix(".mscx"), args.measure),
        "sampled_svg_clearance": {"baseline": base, "swapped": changed},
        "svg_classes": sorted({
            value for path in (before, after) for n in ET.parse(path).getroot().iter()
            for value in class_name(n)
        }),
        "first_system_svg_geometry": {
            kind: {"before": a[kind].total(), "after": b[kind].total(),
                   "unchanged": (a[kind] & b[kind]).total()}
            for kind in CONTEXT_CLASSES
        },
    }
    output = json.dumps(details, indent=2)
    (args.case / "voice-review.json").write_text(output + "\n", encoding="utf-8")
    print(output, flush=True)


if __name__ == "__main__":
    main()
