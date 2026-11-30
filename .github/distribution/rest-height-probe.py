"""Compare two display positions in independently constructed MusicXML."""

import argparse
from hashlib import file_digest
import json
from pathlib import Path
from statistics import median
import subprocess
from xml.etree import ElementTree as ET

import fitz


COLORS = {"quarter": "#C91635", "16th": "#1264B7"}
ZOOM = 4


def note(pitch, duration, voice, kind, staff):
    step, octave = pitch
    return (
        f"<note><pitch><step>{step}</step><octave>{octave}</octave></pitch>"
        f"<duration>{duration}</duration><voice>{voice}</voice>"
        f"<type>{kind}</type><staff>{staff}</staff></note>"
    )


def score(polyphonic, explicit):
    anchor = "<display-step>D</display-step><display-octave>3</display-octave>" if explicit else ""
    bass = (
        note("C3", 192, 2, "half", 2) + "<backup><duration>192</duration></backup>"
        if polyphonic else ""
    )
    voice = 4 if polyphonic else 2
    rests = "".join(
        f'<note color="{COLORS[kind]}"><rest>{anchor}</rest><duration>{duration}</duration>'
        f"<voice>{voice}</voice><type>{kind}</type><staff>2</staff></note>"
        for kind, duration in (("quarter", 96), ("16th", 24))
    )
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n<score-partwise version="4.0">'
        '<part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list>'
        '<part id="P1"><measure number="1"><attributes><divisions>96</divisions>'
        '<time><beats>2</beats><beat-type>4</beat-type></time><staves>2</staves>'
        '<clef number="1"><sign>G</sign><line>2</line></clef>'
        '<clef number="2"><sign>F</sign><line>4</line></clef></attributes>'
        + note("G5", 192, 1, "half", 1)
        + "<backup><duration>192</duration></backup>"
        + bass + rests
        + "".join(note(pitch, 24, voice, "16th", 2) for pitch in ("E3", "F3", "G3"))
        + "</measure></part></score-partwise>\n"
    )


def validate_pair(automatic, explicit):
    trees = [ET.fromstring(xml) for xml in (automatic, explicit)]
    marked = [n for n in trees[1].iter("note") if n.get("color") in COLORS.values()]
    if len(marked) != len(COLORS):
        raise ValueError("Expected exactly two marked rests")
    for note_element in marked:
        rest = note_element.find("rest")
        if (rest.findtext("display-step"), rest.findtext("display-octave")) != ("D", "3"):
            raise ValueError("Explicit input is missing the D3 display pitch")
        rest.clear()
    if ET.tostring(trees[0]) != ET.tostring(trees[1]):
        raise ValueError("Inputs differ outside the two display pitches")


def render(exe, source, output, *, formats=("svg", "pdf", "mscx"), pages=1):
    exit_codes = {}
    for kind in formats:
        target = output / f"{source.stem}.{kind}"
        result = subprocess.run(
            [str(exe), "-o", str(target), str(source)],
            capture_output=True, timeout=100,
        )
        log = result.stdout + result.stderr
        target.with_suffix(f".{kind}.log").write_bytes(log)
        code = result.returncode & 0xFFFFFFFF
        print(f"{target.name}: renderer exit 0x{code:08X}", flush=True)
        if code not in (0, 0xC0000005):
            print(log[-1500:].decode(errors="replace"), flush=True)
            result.check_returncode()
        if kind == "svg" and not target.is_file():
            svg_pages = [output / f"{source.stem}-{index + 1}.svg" for index in range(pages)]
            for page in svg_pages:
                validate_output(page, kind)
            svg_pages[0].replace(target)
        if not target.is_file() or not target.stat().st_size:
            raise ValueError(f"Missing renderer output {target.name}, exit 0x{code:08X}: {log[-1000:]!r}")
        validate_output(target, kind, pages)
        exit_codes[kind] = f"0x{code:08X}"
    return exit_codes


def validate_output(path, kind, pages=1):
    if kind == "pdf":
        data = path.read_bytes()
        with fitz.open(path) as document:
            if not data.startswith(b"%PDF-") or not data.rstrip().endswith(b"%%EOF"):
                raise ValueError(f"Incomplete PDF {path.name}")
            if document.is_repaired or document.page_count != pages:
                raise ValueError(f"Invalid {pages}-page PDF {path.name}")
    else:
        root = ET.parse(path).getroot()
        if kind == "svg" and root.tag != "{http://www.w3.org/2000/svg}svg":
            raise ValueError(f"Invalid SVG {path.name}")
        if kind == "mscx" and (root.tag != "museScore" or root.find("Score") is None):
            raise ValueError(f"Invalid native score {path.name}")


def bass_staff_lines(page):
    segments = [
        (abs(item[1].x - item[2].x), round(item[1].y, 3))
        for drawing in page.get_drawings()
        if "s" in drawing["type"]
        for item in drawing["items"]
        if item[0] == "l" and abs(item[1].y - item[2].y) < 0.001
    ]
    longest = max((length for length, _ in segments), default=0)
    lines = sorted({y for length, y in segments if length > longest * 0.8})
    if len(lines) != 10:
        raise ValueError(f"Expected two five-line staves, found y coordinates {lines}")
    lower = lines[5:]
    spaces = [b - a for a, b in zip(lower, lower[1:])]
    spacing = median(spaces)
    if not all(abs(value - spacing) < spacing / 100 for value in spaces):
        raise ValueError(f"Bass staff distances are inconsistent: {spaces}")
    return lower, spacing


def marked_pixels(page, clip, color):
    raster = page.get_pixmap(matrix=fitz.Matrix(ZOOM, ZOOM), clip=clip, alpha=False)
    samples = raster.samples
    target = bytes.fromhex(color[1:])
    offset = samples.find(target)
    rows = []
    while offset >= 0:
        if offset % 3 == 0:
            rows.append(raster.y + offset // raster.stride)
        offset = samples.find(target, offset + 1)
    if not rows:
        raise ValueError(f"No rendered pixels found for marker {color}")
    return (min(rows) / ZOOM, (max(rows) + 1) / ZOOM)


def positions(path):
    with fitz.open(path) as document:
        if document.page_count != 1:
            raise ValueError(f"Expected a single page in {path.name}")
        page = document[0]
        lower, spacing = bass_staff_lines(page)
        middle = lower[2]
        clip = fitz.Rect(0, lower[0] - spacing * 7, page.rect.width, lower[-1] + spacing * 10)
        result = {}
        for kind, color in COLORS.items():
            edges = marked_pixels(page, clip, color)
            result[kind] = {
                "top_above_middle_in_spaces": round((middle - edges[0]) / spacing, 3),
                "bottom_above_middle_in_spaces": round((middle - edges[1]) / spacing, 3),
                "raster_step_in_spaces": round(1 / (ZOOM * spacing), 4),
            }
        return result


def native_bass_rests(path):
    root = ET.parse(path).getroot()
    measure = root.find("./Score/Staff[@id='2']/Measure")
    if measure is None:
        raise ValueError(f"Missing native bass measure in {path.name}")
    rests = []
    for number, voice in enumerate(measure.findall("voice"), start=1):
        for rest in voice.findall("Rest"):
            rests.append({
                "native_voice": number,
                "properties": ET.tostring(rest, encoding="unicode").strip(),
            })
    if len(rests) < len(COLORS):
        raise ValueError(f"Missing native rests in {path.name}")
    return rests


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("renderer", type=Path, help="MuseScore executable")
    parser.add_argument("output", type=Path, help="Directory for render evidence")
    options = parser.parse_args()
    exe, output = options.renderer.resolve(), options.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    results = {}
    for texture, polyphonic in (("one-bass-voice", False), ("two-bass-voices", True)):
        automatic, explicit = score(polyphonic, False), score(polyphonic, True)
        validate_pair(automatic, explicit)
        pair = results[texture] = {}
        for label, xml in (("automatic", automatic), ("d3", explicit)):
            source = output / f"{texture}-{label}.musicxml"
            source.write_text(xml, encoding="utf-8", newline="\n")
            exits = render(exe, source, output)
            pair[label] = {kind: positions(source.with_suffix(f".{kind}")) for kind in ("svg", "pdf")}
            pair[label]["renderer_exit_by_format"] = exits
            pair[label]["native_bass_rests"] = native_bass_rests(source.with_suffix(".mscx"))
        pair["d3_minus_automatic_in_spaces"] = {
            fmt: {
                duration: round(
                    pair["d3"][fmt][duration]["bottom_above_middle_in_spaces"]
                    - pair["automatic"][fmt][duration]["bottom_above_middle_in_spaces"], 3,
                )
                for duration in COLORS
            }
            for fmt in ("svg", "pdf")
        }
    with exe.open("rb") as renderer:
        digest = file_digest(renderer, "sha256").hexdigest()
    report = json.dumps({"renderer_sha256": digest, "cases": results}, indent=2)
    (output / "measurements.json").write_text(report + "\n", encoding="utf-8")
    print(report)


if __name__ == "__main__":
    main()
