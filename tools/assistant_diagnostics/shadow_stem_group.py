"""Render and check a synthetic shared-stem hypothesis for chapter 6.19."""

import argparse
from collections import Counter
from dataclasses import dataclass
from fractions import Fraction
from hashlib import sha256
from io import BytesIO
import json
import logging
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET


HEADS = {"E": "#310001", "C": "#310002"}
STEMS = {"E": "#320001", "C": "#320002"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def score(shared, marked):
    def note(step, octave, voice, stem, chord=False):
        head_mark = f' color="{HEADS[step]}"' if marked else ""
        stem_mark = f' color="{STEMS[step]}"' if marked else ""
        return (
            f"<note{head_mark}>" + ("<chord/>" if chord else "")
            + f"<pitch><step>{step}</step><octave>{octave}</octave></pitch>"
            + f"<duration>4</duration><voice>{voice}</voice><type>quarter</type>"
            + (f"<stem{stem_mark}>{stem}</stem>" if stem else "") + "</note>"
        )

    if shared:
        notes = note("E", 4, 1, "up") + note("C", 5, 1, None, chord=True)
    else:
        notes = note("C", 5, 1, "up") + "<backup><duration>4</duration></backup>"
        notes += note("E", 4, 2, "down")
    return f"""<?xml version="1.0" encoding="UTF-8"?>
<score-partwise version="4.0">
  <part-list><score-part id="P1"><part-name>Klavier</part-name></score-part></part-list>
  <part id="P1"><measure number="1">
    <attributes><divisions>4</divisions><time><beats>1</beats><beat-type>4</beat-type></time>
      <clef><sign>G</sign><line>2</line></clef></attributes>
    {notes}
  </measure></part>
</score-partwise>
"""


def notes_in(source):
    measures = ET.fromstring(source).findall("./part/measure")
    require(len(measures) == 1, "Expected one synthetic measure")
    measure = measures[0]
    divisions = int(measure.findtext("attributes/divisions"))
    cursor = last_attack = Fraction(0)
    notes = []
    for item in measure:
        if item.tag == "attributes":
            continue
        require(item.tag in {"note", "backup"}, f"Unsupported fixture element {item.tag}")
        duration = Fraction(int(item.findtext("duration")), divisions)
        require(duration > 0, "Expected a positive duration")
        if item.tag == "backup":
            cursor -= duration
            require(cursor >= 0, "Backup before the measure start")
            continue
        pitch = (item.findtext("pitch/step"), int(item.findtext("pitch/alter", "0")), int(item.findtext("pitch/octave")))
        chord = item.find("chord") is not None
        if not chord:
            last_attack = cursor
            cursor += duration
        notes.append((pitch, last_attack, duration, item.findtext("voice"), chord))
    return notes


def source_without_marks(source):
    root = ET.fromstring(source)
    for node in root.iter():
        if node.tag in {"note", "stem"}:
            node.attrib.pop("color", None)
    return ET.tostring(root)


def verify_source_pair(baseline, candidate):
    before, after = notes_in(baseline), notes_in(candidate)
    require(len(before) == len(after) == 2, "Expected two pitched noteheads")
    keys = Counter(row[:3] for row in before)
    require(keys == Counter(row[:3] for row in after), "Pitch, onset or duration changed")
    require(len({(onset, duration) for _, onset, duration in keys}) == 1,
            "Expected equal onset and duration")
    require(len({row[3] for row in before}) == 2 and not any(row[4] for row in before),
            "Baseline lacks independent written voices")
    require(len({row[3] for row in after}) == 1 and [row[4] for row in after] == [False, True],
            "Candidate lacks one written chord")
    return [dict(step=step, alter=alter, octave=octave, onset=str(onset), duration=str(duration))
            for (step, alter, octave), onset, duration in sorted(keys)]


def color_hex(color):
    if color is None:
        return None
    require(len(color) == 3, "Expected RGB ink")
    return "#" + "".join(f"{round(channel * 255):02x}" for channel in color)


def geometry(value):
    if isinstance(value, (str, int, float, type(None))):
        return value
    return tuple(geometry(item) for item in value)


@dataclass(frozen=True)
class Stem:
    x: float
    top: float
    bottom: float
    width: float

    def meets_head_envelope(self, envelope):
        left, top, right, bottom = envelope
        reserve = 0.05
        half_width = self.width / 2
        return (max(self.x - half_width, left) + reserve < min(self.x + half_width, right)
                and max(self.top, top) + reserve < min(self.bottom, bottom))


def inspect_pdf(path, fitz, ttfont):
    with fitz.open(path) as pdf:
        require(len(pdf) == 1, "Expected one synthetic PDF page")
        page = pdf[0]
        require(not page.get_images(), "Unsupported image in synthetic PDF")
        fonts = [font[0] for font in page.get_fonts(full=True) if font[1] == "ttf" and font[3].endswith("Leland")]
        require(len(fonts) == 1, "Expected one embedded Leland font")
        with ttfont(BytesIO(pdf.extract_font(fonts[0])[3])) as font:
            heads, stems = {}, {}
            complete, outside_stems = Counter(), Counter()

            def observe(signature, *, stem=False):
                complete[signature] += 1
                if not stem:
                    outside_stems[signature] += 1

            observe(("page", tuple(page.rect), page.rotation))
            for span in page.get_texttrace():
                mark = color_hex(span["color"])
                for code, gid, origin, bounds in span["chars"]:
                    signature = ("text", code, origin, bounds, span["font"], span["size"],
                                 span["dir"], span["type"], span["opacity"], span["linewidth"])
                    observe(signature)
                    if mark in HEADS.values():
                        require(mark not in heads and code == 0xe0a4 and span["font"] == "Leland",
                                "A head mark did not bind to one solid Leland head")
                        glyph = font["glyf"][font.getGlyphName(gid)]
                        scale = span["size"] / font["head"].unitsPerEm
                        x, y = origin
                        heads[mark] = (x + scale * glyph.xMin, y - scale * glyph.yMax,
                                       x + scale * glyph.xMax, y - scale * glyph.yMin)
                    else:
                        require(mark == "#000000", "Unexpected text paint")

            for drawing in page.get_drawings():
                mark = color_hex(drawing["color"])
                fill = color_hex(drawing["fill"])
                fields = ("type", "items", "closePath", "even_odd", "width", "lineCap",
                          "lineJoin", "dashes", "stroke_opacity", "fill_opacity")
                signature = ("path", *(geometry(drawing[field]) for field in fields))
                if mark in STEMS.values():
                    require(mark not in stems and drawing["type"] == "s" and fill is None
                            and len(drawing["items"]) == 1, "A stem mark did not bind to one line")
                    kind, start, end = drawing["items"][0]
                    require(kind == "l" and abs(start.x - end.x) < 0.001 and start.y != end.y,
                            "Expected a vertical stem line")
                    stems[mark] = Stem(start.x, min(start.y, end.y), max(start.y, end.y), drawing["width"])
                    observe(signature, stem=True)
                else:
                    require(mark in {None, "#000000"} and fill in {None, "#000000", "#ffffff"},
                            "Unexpected path paint")
                    observe(signature)
    return complete, outside_stems, heads, stems


def run_renderer(renderer, source, pdf):
    source_before = source.read_bytes()
    completed = subprocess.run([str(renderer), "-o", str(pdf), str(source)],
                               capture_output=True, timeout=120, check=False)
    pdf.with_suffix(".log").write_bytes(completed.stdout + completed.stderr)
    require(completed.returncode == 0 and pdf.is_file(), f"Render failed. See {pdf.with_suffix('.log')}")
    require(source.read_bytes() == source_before, f"Renderer changed {source.name}")
    return {"musicxml_sha256": sha256(source_before).hexdigest(), "pdf_sha256": sha256(pdf.read_bytes()).hexdigest()}


def render_frame(output, name, shared, renderer, fitz, ttfont):
    plain_score, marked_score = score(shared, False), score(shared, True)
    require(source_without_marks(plain_score) == source_without_marks(marked_score),
            f"Source marks changed the MusicXML for {name}")
    results = []
    for marked, score_data in ((False, plain_score), (True, marked_score)):
        basename = f"{name}-markiert" if marked else name
        source = output / f"{basename}.musicxml"
        pdf = output / f"{basename}.pdf"
        source.write_bytes(score_data.encode("utf-8"))
        hashes = run_renderer(renderer, source, pdf)
        results.append((hashes, inspect_pdf(pdf, fitz, ttfont)))
    (plain_hashes, (plain, _, _, _)), (marked_hashes, (marked, outside, heads, stems)) = results
    require(plain == marked, f"Source marks changed the rendered geometry for {name}")
    owners = {"E": ("E", "C")} if shared else {"E": ("E",), "C": ("C",)}
    require(set(heads) == set(HEADS.values()), "Missing source-bound head")
    require(set(stems) == {STEMS[step] for step in owners}, "Unexpected source-bound stems")
    contacts = {}
    for stem, attached_heads in owners.items():
        observed = tuple(step for step in HEADS if stems[STEMS[stem]].meets_head_envelope(heads[HEADS[step]]))
        require(observed == attached_heads, f"Unexpected PDF head attachments for {name}/{stem}")
        contacts[STEMS[stem]] = [HEADS[step] for step in observed]
    return {
        "plain": plain_hashes,
        "marked": marked_hashes,
        "stems": len(stems),
        "stem_head_envelope_contacts": contacts,
    }, outside


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--renderer", type=Path, required=True, help="MuseScore executable")
    parser.add_argument("--out", type=Path, required=True, help="New folder for the synthetic outputs")
    args = parser.parse_args()
    try:
        import fitz
        from fontTools.ttLib import TTFont
    except ImportError as error:
        parser.exit(1, f"PDF reader missing. Install PyMuPDF and fontTools. {error}\n")
    logging.getLogger("fontTools.ttLib").setLevel(logging.ERROR)
    renderer, output = args.renderer.resolve(strict=True), args.out.resolve()
    require(renderer.is_file(), "Renderer must be a file")
    output.mkdir(parents=True, exist_ok=False)
    version = subprocess.run([str(renderer), "--version"], capture_output=True, text=True,
                             encoding="utf-8", errors="replace", timeout=20, check=True)
    version_lines = (version.stdout + version.stderr).splitlines()
    renderer_version = next((line.strip() for line in version_lines if "MuseScore" in line), "")
    require(bool(renderer_version), "MuseScore version was not reported")
    notes = verify_source_pair(score(False, False), score(True, False))
    before, before_outside = render_frame(output, "getrennt", False, renderer, fitz, TTFont)
    after, after_outside = render_frame(output, "gemeinsam", True, renderer, fitz, TTFont)
    require(before_outside == after_outside, "PDF geometry outside the marked stems changed")
    report = {
        "scope": "synthetic shared-stem hypothesis",
        "renderer_version": renderer_version,
        "renderer_file_sha256": sha256(renderer.read_bytes()).hexdigest(),
        "duration_unit": "quarter note",
        "conserved_notes": notes,
        "baseline": before,
        "candidate": after,
        "pdf_geometry_outside_stems_equal": True,
        "engraving_decision": "open",
    }
    serialized = json.dumps(report, ensure_ascii=False, indent=2) + "\n"
    (output / "nachweis.json").write_text(serialized, encoding="utf-8")
    print(serialized, end="")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(f"Schattenprobe abgebrochen. {error}") from error
