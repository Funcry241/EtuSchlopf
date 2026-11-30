"""Read-only experiments on an already published score and its render."""

import argparse
from hashlib import file_digest
from importlib.util import module_from_spec, spec_from_file_location
import json
from pathlib import Path
from statistics import median
from xml.etree import ElementTree as ET

import fitz


def load_renderer():
    spec = spec_from_file_location("rest_height_probe", Path(__file__).with_name("rest-height-probe.py"))
    module = module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


render_probe = load_renderer()
GLYPHS = {"quarter": 0xE4E5, "16th": 0xE4E7}
COLORS = {kind: bytes.fromhex(color[1:]) for kind, color in render_probe.COLORS.items()}
NEIGHBOR_ONSETS = {
    "neighbor-first-up": (0,),
    "neighbor-up": (96,),
    "neighbors-up": (0, 96),
}


def rgb(values):
    if values is not None and len(values) == 3:
        return bytes(round(value * 255) for value in values)
    return None


def onsets(measure):
    cursor = last = 0
    for value in measure:
        duration = int(value.findtext("duration", "0"))
        if value.tag == "backup":
            cursor -= duration
        elif value.tag == "forward":
            cursor += duration
        elif value.tag == "note":
            if value.find("chord") is None:
                last = cursor
                cursor += duration
            yield last, value


def chosen_notes(tree, options):
    bar = tree.find(f"./part/measure[@number='{options.measure}']")
    if bar is None:
        raise ValueError("Target measure missing")
    bass = [(tick, n) for tick, n in onsets(bar) if n.findtext("staff") == "2"]
    chosen = {}
    for tick, n in bass:
        kind = n.findtext("type")
        if n.findtext("voice") != options.voice or n.find("rest") is None:
            continue
        if (tick, n.findtext("duration"), kind) in ((0, "96", "quarter"), (96, "24", "16th")):
            if kind in chosen:
                raise ValueError(f"Duplicate target rest {kind}")
            chosen[kind] = n
    if chosen.keys() != GLYPHS.keys():
        raise ValueError(f"Expected target rest pair, found {list(chosen)}")
    return bass, chosen


def write_variant(options, case, variant):
    path = case / f"{variant}.musicxml"
    if variant == "original":
        path.write_bytes(options.source.read_bytes())
        return path
    tree = ET.parse(options.source)
    bass, chosen = chosen_notes(tree, options)
    for kind, note in chosen.items():
        note.set("color", render_probe.COLORS[kind])
        rest = note.find("rest")
        if (rest.findtext("display-step"), rest.findtext("display-octave")) != ("D", "3"):
            raise ValueError(f"Target {kind} lacks D3")
        if variant == "automatic":
            rest.remove(rest.find("display-step"))
            rest.remove(rest.find("display-octave"))
    for onset in NEIGHBOR_ONSETS.get(variant, ()):
        matches = [
            n for tick, n in bass if tick == onset
            and n.findtext("voice") != options.voice and n.find("pitch/octave") is not None
        ]
        if len(matches) != 1:
            raise ValueError(f"Expected one competing pitched onset at tick {onset}")
        octave = matches[0].find("pitch/octave")
        octave.text = str(int(octave.text) + 1)
    tree.write(path, encoding="utf-8", xml_declaration=True)
    return path


def staff_centers(page, x):
    staves = {}
    for drawing in page.get_drawings():
        if "s" not in drawing["type"]:
            continue
        for item in drawing["items"]:
            if item[0] != "l":
                continue
            a, b = item[1:]
            left, right = sorted((a.x, b.x))
            if abs(a.y - b.y) < 0.005 and left - 0.5 <= x <= right + 0.5 and right - left > 30:
                staves.setdefault((round(left, 2), round(right, 2)), set()).add(round(a.y, 3))
    groups = []
    for values in staves.values():
        ordered = sorted(values)
        for index in range(len(ordered) - 4):
            lines = ordered[index:index + 5]
            steps = [b - a for a, b in zip(lines, lines[1:])]
            if max(steps) - min(steps) < 0.02 and min(steps) > 2:
                groups.append((lines[2], median(steps)))
    return sorted(set(groups))


def bass_middle(page, x):
    groups = staff_centers(page, x)
    if len(groups) < 2:
        raise ValueError(f"Unbound bass staff at x={x:.3f}, staff candidates {groups}")
    return groups[1]


def pdf_marks(path, prior=None):
    result = {}
    with fitz.open(path) as doc:
        page = doc[0]
        candidates = [
            (char[0], char[2], rgb(span["color"]))
            for span in page.get_texttrace() for char in span["chars"]
            if char[0] in GLYPHS.values()
        ]
        for kind, code in GLYPHS.items():
            if prior is None:
                matches = [xy for glyph, xy, color in candidates if glyph == code and color == COLORS[kind]]
            else:
                x, y = prior[kind]["xy"]
                matches = [
                    xy for glyph, xy, _ in candidates
                    if glyph == code and abs(xy[0] - x) < 0.35 and abs(xy[1] - y) < 0.35
                ]
            if len(matches) != 1:
                raise ValueError(f"{path.name}: expected one {kind} glyph, found {matches}")
            x, y = matches[0]
            middle, spacing = bass_middle(page, x)
            result[kind] = {"xy": [round(x, 3), round(y, 3)],
                            "origin_above_middle": round((middle - y) / spacing, 3)}
    return result


def svg_marks(path):
    result = {}
    with fitz.open(path) as doc:
        page = doc[0]
        shapes = page.get_drawings()
        for kind, color in COLORS.items():
            boxes = [d["rect"] for d in shapes if rgb(d.get("fill")) == color]
            if len(boxes) != 1:
                raise ValueError(f"{path.name}: expected one {kind} contour, found {len(boxes)}")
            bounds = boxes[0]
            middle, spacing = bass_middle(page, (bounds.x0 + bounds.x1) / 2)
            result[kind] = {
                "top_above_middle": round((middle - bounds.y0) / spacing, 3),
                "bottom_above_middle": round((middle - bounds.y1) / spacing, 3),
            }
    return result


def native_targets(tree, ordinal):
    measures = tree.findall("./Score/Staff[@id='2']/Measure")
    if not 0 < ordinal <= len(measures):
        raise ValueError(f"Missing native measure ordinal {ordinal}")
    measure = measures[ordinal - 1]
    matches = {}
    for index, voice in enumerate(measure.findall("voice"), start=1):
        for rest in voice.findall("Rest"):
            color = rest.find("color")
            if color is None:
                continue
            kind = rest.findtext("durationType")
            actual = bytes(int(color.get(channel)) for channel in "rgb")
            if kind in COLORS and actual == COLORS[kind]:
                if kind in matches:
                    raise ValueError(f"Duplicate native {kind}")
                matches[kind] = (index, rest)
    if matches.keys() != GLYPHS.keys():
        raise ValueError(f"Missing native marked rest: {list(matches)}")
    return measure, matches


def native_readback(path, measure_number):
    _, targets = native_targets(ET.parse(path), measure_number)
    return {
        kind: {
            "voice": index,
            "offset": rest.find("offset").attrib if rest.find("offset") is not None else None,
            "autoplace": rest.findtext("autoplace"),
            "alignWithOtherRests": rest.findtext("alignWithOtherRests"),
        }
        for kind, (index, rest) in targets.items()
    }


def native_variant(source, output, variant, ordinal):
    tree = ET.parse(source)
    measure, targets = native_targets(tree, ordinal)
    if variant.startswith("alignment-off"):
        for _, rest in targets.values():
            setting = rest.find("alignWithOtherRests")
            if setting is None:
                setting = ET.SubElement(rest, "alignWithOtherRests")
            setting.text = "0"
    if variant == "swap-native-voices":
        voices = measure.findall("voice")
        indices = {index for index, _ in targets.values()}
        if len(indices) != 1 or 1 in indices or voices[0].find("Chord") is None:
            return None
        current = voices[indices.pop() - 1]
        first = voices[0]
        measure[:] = [current if child is first else first if child is current else child for child in measure]
    tree.write(output, encoding="utf-8", xml_declaration=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("renderer", "source", "published_pdf", "output"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--measure", required=True, type=int)
    parser.add_argument("--voice", required=True)
    options = parser.parse_args()
    options.renderer = options.renderer.resolve()
    output = options.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    with fitz.open(options.published_pdf) as pdf:
        pages = pdf.page_count
    report = {}
    for variant in ("original", "marked", "automatic", *NEIGHBOR_ONSETS):
        source = write_variant(options, output, variant)
        formats = ("pdf",) if variant == "original" else ("pdf", "svg", "mscx")
        exits = render_probe.render(options.renderer, source, output, formats=formats, pages=pages)
        report[variant] = {"renderer_exits": exits}
        if variant != "original":
            report[variant].update(
                pdf=pdf_marks(source.with_suffix(".pdf")),
                svg=svg_marks(source.with_suffix(".svg")),
                native=native_readback(source.with_suffix(".mscx"), options.measure),
            )
    marks = report["marked"]["pdf"]
    report["original"]["pdf"] = pdf_marks(output / "original.pdf", marks)
    report["published_pdf"] = pdf_marks(options.published_pdf, marks)
    native_sources = {
        "native-baseline": "marked",
        "alignment-off": "marked",
        "alignment-off-with-second-up": "neighbor-up",
        "swap-native-voices": "marked",
    }
    for variant, native_source in native_sources.items():
        case = native_variant(output / f"{native_source}.mscx", output / f"{variant}.mscx", variant, options.measure)
        if case is None:
            report[variant] = {"status": "no separate first sounding voice and shared rest voice"}
            continue
        exits = render_probe.render(options.renderer, case, output, formats=("pdf", "svg"), pages=pages)
        report[variant] = dict(
            renderer_exits=exits, pdf=pdf_marks(case.with_suffix(".pdf")),
            svg=svg_marks(case.with_suffix(".svg")), native=native_readback(case, options.measure),
        )
    with options.renderer.open("rb") as renderer, options.source.open("rb") as source:
        provenance = {"renderer_sha256": file_digest(renderer, "sha256").hexdigest(),
                      "source_sha256": file_digest(source, "sha256").hexdigest()}
    summary = json.dumps({"provenance": provenance, "variants": report}, indent=2)
    (output / "measurements.json").write_text(summary + "\n", encoding="utf-8")
    print(summary, flush=True)


if __name__ == "__main__":
    main()
