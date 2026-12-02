"""Fetch the Vienna 4×22 p02 inputs and check the packaged r2070 result."""

import argparse
from collections import Counter
import hashlib
import io
import json
import math
from pathlib import Path
import urllib.request
import zipfile
import zlib
from xml.etree import ElementTree


STEM = "Chopin_op10_no3_p02"
ARCHIVE_ROOT = "https://repo.mdw.ac.at/projects/IWK/the_vienna_4x22_piano_corpus/data"
MIDI_ARCHIVE_SHA256 = "104adc24bc5bccc133fa174ff0055d88cd7a237005d233df52787bdc15d8e6af"
MIDI_SHA256 = "cb10989cb0fd534ba9cbee5473e321e9b68d3e6464356625c080e67fb3391d47"
WAV_SHA256 = "4171005671699df29f58a2a29ea9685b56956e20b270d91a4e22f9aa28eedcba"
MASTER_SHA256 = "7de6379c93d1190547734888a320566a1d0a6849b5605b64e69a13fcf42d524d"
RENDER_SHA256 = "720355be9dee029786487f3824182dc18c6f5cf52426afcae59266a4a45eab96"
PDF_SHA256 = "c006c4633a2c4733171a8170fc22123f05161c00c4d7b21984fa509b4954403a"
MSCX_SHA256 = "1be58677a4ceda2e6a73a2fc055dda793aea986508ac2bce97f205a9bae853c4"
EXPECTED_POSITIONED_RESTS = 9
RENDERER_CREATOR = "MuseScore Studio Version: 4.7.5"
DPI = 144
GALLERY_PAGES = 58
GALLERY_SCORES = {
    *(f"etude-{number}-r2067.pdf" for number in range(1, 11)),
    "bwv847-fuge-r2067.pdf",
    "chopin-op10-no3-p01-r2067.pdf",
    "chopin-op10-no3-p02-r2067.pdf",
    "mozart-k331-p01-r2067.pdf",
    "schubert-d783-no15-p18-r2067.pdf",
}


class ProbeError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise ProbeError(message)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def fetch(name, length, *, byte_range=None, archive_length=None):
    headers = {"Accept-Encoding": "identity"}
    if byte_range is not None:
        headers["Range"] = f"bytes={byte_range}"
    request = urllib.request.Request(f"{ARCHIVE_ROOT}/{name}", headers=headers)
    with urllib.request.urlopen(request, timeout=60) as response:
        if byte_range is not None:
            expected = f"bytes {byte_range}/{archive_length}"
            require(response.status == 206 and response.headers.get("Content-Range") == expected,
                    "Official audio ZIP did not return the pinned byte range")
        else:
            require(response.status == 200, "Official MIDI ZIP download failed")
        data = response.read(length + 1)
        require(len(data) == length, "Official corpus download has an unexpected length")
        return data


def prepare(directory):
    # Werner Goebl, The Vienna 4×22 Piano Corpus (mdw, 2017), CC BY 4.0.
    # Archive references and attribution are in docs/THIRD_PARTY_NOTICES.md.
    midi_zip = fetch("midi.zip", 875165)
    require(sha256(midi_zip) == MIDI_ARCHIVE_SHA256, "Official MIDI ZIP checksum mismatch")
    with zipfile.ZipFile(io.BytesIO(midi_zip)) as archive:
        midi = archive.read(f"midi/{STEM}.mid")
    # The published audio ZIP is 1.3 GB. Fetch only the exact deflate payload
    # of audio/Chopin_Etude/Chopin_op10_no3_p02.wav in that archive version.
    wav_zip_member = fetch("audio.zip", 11201208, byte_range="614302904-625504111",
                           archive_length=1295130820)
    inflater = zlib.decompressobj(wbits=-zlib.MAX_WBITS)
    wav = inflater.decompress(wav_zip_member, 13293809)
    require(len(wav) == 13293808 and inflater.eof and not inflater.unused_data,
            "Official WAV did not decode as the pinned ZIP member")
    require(sha256(midi) == MIDI_SHA256, "Original Chopin p02 MIDI checksum mismatch")
    require(sha256(wav) == WAV_SHA256, "Original Chopin p02 WAV checksum mismatch")
    (directory / f"{STEM}.mid").write_bytes(midi)
    (directory / f"{STEM}.wav").write_bytes(wav)


def different_pixels(width, height, actual, reference):
    left, top, right, bottom = width, height, 0, 0
    count = 0
    stride = width * 3
    for y in range(height):
        start = y * stride
        actual_row = actual[start:start + stride]
        reference_row = reference[start:start + stride]
        if actual_row == reference_row:
            continue
        for offset in range(0, stride, 3):
            if actual_row[offset:offset + 3] != reference_row[offset:offset + 3]:
                x = offset // 3
                left, top = min(left, x), min(top, y)
                right, bottom = max(right, x + 1), max(bottom, y + 1)
                count += 1
    return count, (left, top, right, bottom)


def embedded_font_fingerprints(document, page):
    fonts = []
    for xref, _, _, name, *_ in sorted(page.get_fonts(), key=lambda font: font[3])[:16]:
        embedded = document.extract_font(xref)[3]
        fonts.append({"name": name[:80], "bytes": len(embedded), "sha256": sha256(embedded)})
    return fonts


def layout_delta(actual, reference):
    return {
        "actual_total": actual.total(),
        "gallery_total": reference.total(),
        "actual_only": (actual - reference).total(),
        "gallery_only": (reference - actual).total(),
    }


def glyph_positions(page):
    return Counter((span["font"], round(char[2][0], 5), round(char[2][1], 5))
                   for span in page.get_texttrace() for char in span["chars"])


def drawing_rectangles(page):
    return Counter(tuple(round(value, 5) for value in drawing["rect"]) for drawing in page.get_drawings())


def pdf_layout_diagnostics(actual_page, reference_page):
    return json.dumps({
        "page_contents_sha256": {
            "actual": sha256(actual_page.read_contents()),
            "gallery": sha256(reference_page.read_contents()),
        },
        "embedded_fonts": {
            "actual": embedded_font_fingerprints(actual_page.parent, actual_page),
            "gallery": embedded_font_fingerprints(reference_page.parent, reference_page),
        },
        "glyph_origins": layout_delta(glyph_positions(actual_page), glyph_positions(reference_page)),
        "drawing_rects": layout_delta(drawing_rectangles(actual_page), drawing_rectangles(reference_page)),
    }, ensure_ascii=True, separators=(",", ":"))


def verify_page(actual, reference, label):
    import pymupdf

    actual_image = actual.get_pixmap(dpi=DPI, colorspace=pymupdf.csRGB, alpha=False)
    reference_image = reference.get_pixmap(dpi=DPI, colorspace=pymupdf.csRGB, alpha=False)
    actual_size = (actual_image.width, actual_image.height)
    reference_size = (reference_image.width, reference_image.height)
    actual_samples, reference_samples = actual_image.samples, reference_image.samples
    if actual_size == reference_size and actual_samples == reference_samples:
        return
    if actual_size == reference_size:
        count, bounds = different_pixels(*actual_size, actual_samples, reference_samples)
        mismatch = f"changed pixels={count}; bounds (left, top, right exclusive, bottom exclusive)={bounds}"
    else:
        mismatch = f"actual raster size={actual_size}; gallery raster size={reference_size}"
    raise ProbeError(f"{label} differs from the gallery at {DPI} dpi. {mismatch}. "
                     f"Page diagnostics={pdf_layout_diagnostics(actual, reference)}")


def verify_pdf(actual_pdf, reference_pdf, *, single_page=True):
    import pymupdf

    require(pymupdf.VersionBind == "1.26.6", "Unexpected PDF rasterizer version")
    label = "Chopin p02 PDF" if single_page else reference_pdf.name
    with pymupdf.open(actual_pdf) as actual, pymupdf.open(reference_pdf) as reference:
        if single_page:
            require(actual.page_count == reference.page_count == 1, "Expected one Chopin p02 PDF page")
        else:
            require(actual.page_count == reference.page_count > 0,
                    f"{label}: expected {reference.page_count} PDF pages, found {actual.page_count}")
        require(actual.metadata.get("creator") == reference.metadata.get("creator") == RENDERER_CREATOR,
                f"Unexpected {label} renderer version")
        for index in range(reference.page_count):
            page_label = label if single_page else f"{label} page {index + 1}"
            verify_page(actual[index], reference[index], page_label)
        return reference.page_count


def verify_gallery(generated, gallery):
    for label, directory in (("Gallery", gallery), ("Generated", generated)):
        names = {path.name for path in directory.glob("*-r2067.pdf") if path.is_file()}
        require(names == GALLERY_SCORES,
                f"{label} r2067 PDFs differ from the expected 15 scores "
                f"(missing={len(GALLERY_SCORES - names)}, extra={len(names - GALLERY_SCORES)})")
    pages = sum(verify_pdf(generated / name, gallery / name, single_page=False) for name in sorted(GALLERY_SCORES))
    require(pages == GALLERY_PAGES, f"Expected {GALLERY_PAGES} gallery pages, checked {pages}")
    return {"passed": True, "scores": len(GALLERY_SCORES), "pages": pages, "dpi": DPI}


def result_stem(directory):
    runs = [p for p in (directory / "EtuSchlopf-Ergebnisse").glob("Lauf-*") if p.is_dir()]
    require(len(runs) == 1, "Expected exactly one fresh result directory from the packaged EXE")
    return runs[0] / STEM


def positioned_rests(path):
    root = ElementTree.parse(path).getroot()
    require(root.tag == "museScore" and root.findtext("programVersion") == "4.7.5",
            "Chopin p02 MSCX must come from MuseScore Studio 4.7.5")
    positions = {}
    for staff in root.findall("./Score/Staff"):
        for measure_index, measure in enumerate(staff.findall("Measure"), 1):
            for voice_index, voice in enumerate(measure.findall("voice"), 1):
                for rest_index, rest in enumerate(voice.findall("Rest"), 1):
                    autoplace = rest.findtext("autoplace")
                    alignment = rest.findtext("alignWithOtherRests")
                    if autoplace != "0" and alignment != "0":
                        continue
                    offset = rest.find("offset")
                    require(autoplace == alignment == "0" and offset is not None,
                            "Chopin p02 MSCX has an incomplete rest placement")
                    key = (staff.get("id"), measure_index, voice_index, rest_index,
                           rest.findtext("durationType"), rest.findtext("dots", "0"))
                    require(key not in positions, "Chopin p02 MSCX repeats a rest occurrence")
                    positions[key] = (float(offset.attrib["x"]), float(offset.attrib["y"]))
    return positions


def verify_native_score(actual, reference):
    require(sha256(reference.read_bytes()) == MSCX_SHA256, "Accepted MSCX reference changed")
    expected = positioned_rests(reference)
    observed = positioned_rests(actual)
    require(len(expected) == EXPECTED_POSITIONED_RESTS and expected.keys() == observed.keys(),
            "Chopin p02 MSCX has different manually positioned rests")
    require(all(math.isclose(a, b, rel_tol=0.0, abs_tol=1e-6)
                for key in expected for a, b in zip(observed[key], expected[key])),
            "Chopin p02 MSCX has different rest offsets")
    return len(observed)


def verify_native_receipts(report, native, pdf):
    receipts = report.read_text(encoding="utf-8-sig").splitlines()
    require([line for line in receipts if line.startswith("Ergebnis: ")] == ["Ergebnis: OK"],
            "Fresh Chopin p02 result report does not record success")
    native_hash = sha256(native.read_bytes())
    pdf_hash = sha256(pdf.read_bytes())
    native_field = "NativeMscxFileSha256 "
    pdf_field = "PDF-Datei-Fingerprint: PdfFileSha256 "
    require([line for line in receipts if line.startswith(native_field)] == [native_field + native_hash],
            "Chopin p02 report does not bind the generated MSCX")
    pdf_receipts = [line for line in receipts if line.startswith(pdf_field)]
    require(len(pdf_receipts) == 1 and pdf_receipts[0].startswith(pdf_field + pdf_hash + ";"),
            "Chopin p02 report does not bind the generated PDF")


def verify_run(directory, gallery, proof, reopened_pdf):
    require(sha256((directory / f"{STEM}.mid").read_bytes()) == MIDI_SHA256,
            "Original Chopin p02 MIDI changed during the packaged run")
    require(sha256((directory / f"{STEM}.wav").read_bytes()) == WAV_SHA256,
            "Original Chopin p02 WAV changed during the packaged run")
    actual = result_stem(directory)
    require(sha256(actual.with_suffix(".musicxml").read_bytes()) == MASTER_SHA256,
            "Chopin p02 Master MusicXML differs from the Windows acceptance run")
    require(sha256(actual.with_suffix(".render.musicxml").read_bytes()) == RENDER_SHA256,
            "Chopin p02 Render MusicXML differs from the Windows acceptance run")
    reference = gallery / "chopin-op10-no3-p02-r2070"
    reference_pdf = reference.with_suffix(".pdf")
    require(sha256(reference_pdf.read_bytes()) == PDF_SHA256, "Accepted PDF reference changed")
    actual_pdf = actual.with_suffix(".pdf")
    native_score = actual.with_suffix(".mscx")
    rest_count = verify_native_score(native_score, reference.with_suffix(".mscx"))
    verify_native_receipts(actual.with_suffix(".result.txt"), native_score, actual_pdf)
    verify_pdf(actual_pdf, reference_pdf)
    verify_pdf(reopened_pdf, actual_pdf)
    with proof.open("x", encoding="utf-8", newline="\n") as output:
        json.dump({
            "project": STEM,
            "passed": True,
            "master_matches_acceptance": True,
            "render_matches_acceptance": True,
            "pdf_pixels_match_acceptance": True,
            "native_output_receipts_match": True,
            "native_positioned_rests": rest_count,
            "reopened_native_pdf_pixels_match": True,
            "pdf_dpi": DPI,
            "pdf_pages": 1,
        }, output, indent=2)
        output.write("\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("prepare").add_argument("directory", type=Path)
    verify = commands.add_parser("verify")
    verify.add_argument("directory", type=Path)
    verify.add_argument("gallery", type=Path)
    verify.add_argument("proof", type=Path)
    verify.add_argument("reopened_pdf", type=Path)
    pdf = commands.add_parser("pdf", help="compare one p02 PDF page without downloading or running the EXE")
    pdf.add_argument("actual", type=Path)
    pdf.add_argument("reference", type=Path)
    gallery = commands.add_parser("gallery", help="compare the 15 public r2067 PDFs at 144 dpi")
    gallery.add_argument("generated", type=Path)
    gallery.add_argument("reference", type=Path)
    args = parser.parse_args()
    probe = "r2067 gallery comparison" if args.command == "gallery" else "Chopin p02 probe"
    try:
        if args.command == "prepare":
            prepare(args.directory)
        elif args.command == "verify":
            verify_run(args.directory, args.gallery, args.proof, args.reopened_pdf)
        elif args.command == "pdf":
            verify_pdf(args.actual, args.reference)
            print(f"Chopin p02 PDF is pixel-identical to the gallery at {DPI} dpi")
        else:
            print(json.dumps(verify_gallery(args.generated, args.reference), separators=(",", ":")))
    except ProbeError as error:
        parser.exit(1, f"{probe} failed: {error}\n")
    except (OSError, ValueError, KeyError, ImportError, RuntimeError, ElementTree.ParseError,
            zipfile.BadZipFile, zlib.error) as error:
        parser.exit(1, f"{probe} could not complete ({type(error).__name__})\n")


if __name__ == "__main__":
    main()
