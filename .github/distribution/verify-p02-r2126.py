"""Fetch the Vienna 4×22 p02 inputs and check a packaged Windows result."""

import argparse
from collections import Counter
import hashlib
import io
import json
import math
from pathlib import Path
from typing import NamedTuple
import urllib.request
import zipfile
import zlib
from xml.etree import ElementTree


STEM = "Chopin_op10_no3_p02"
ARCHIVE_ROOT = "https://repo.mdw.ac.at/projects/IWK/the_vienna_4x22_piano_corpus/data"
MIDI_ARCHIVE_SHA256 = "104adc24bc5bccc133fa174ff0055d88cd7a237005d233df52787bdc15d8e6af"
MIDI_SHA256 = "cb10989cb0fd534ba9cbee5473e321e9b68d3e6464356625c080e67fb3391d47"
WAV_SHA256 = "4171005671699df29f58a2a29ea9685b56956e20b270d91a4e22f9aa28eedcba"
RENDERER_CREATOR = "MuseScore Studio Version: 4.7.5"
DPI = 144
GALLERY_PAGES = 58
GALLERY_SLUGS = {
    *(f"etude-{number}" for number in range(1, 11)),
    "bwv847-fuge",
    "chopin-op10-no3-p01",
    "chopin-op10-no3-p02",
    "mozart-k331-p01",
    "schubert-d783-no15-p18",
}


class PublicInput(NamedTuple):
    midi_sha256: str
    wav_sha256: str
    wav_range: str
    wav_size: int


PUBLIC_INPUTS = {
    "Chopin_op10_no3_p02": PublicInput(MIDI_SHA256, WAV_SHA256, "614302904-625504111", 13293808),
    "Chopin_op10_no3_p01": PublicInput(
        "80dcfd48414a859e325b0fef197a57808a1758dd366469b7ab9174522027ba72",
        "660d8ebd492206340e5efb436722fc8cd721488b4d61ad608af063c0f759d029",
        "601831985-614302831", 15103876,
    ),
    "Mozart_K331_1st-mov_p01": PublicInput(
        "186a16865316d3f9b74c81ef322ec9b11440ab372ec62a1b6eba5eb7666f4f77",
        "b51cc4950ffbcf7348c4e606d2d6f38adba40bcc7aebc07896708fd6b165ca89",
        "873321574-886256752", 18626476,
    ),
}

# Bound directly to the accepted r2076 Windows corpus Master and Render.
PUBLIC_XML_R2076 = {
    "Chopin_op10_no3_p01": (
        "e381f50c7fe4195c152cb2434b40802066b09d263b993c24951b330d4c9e5718",
        "300fc3beb59b86cb857449cfdc2a85b5774338f48690a18a1bbf96c1f62cdbd6",
    ),
    "Mozart_K331_1st-mov_p01": (
        "abf2e84aa1b94e7da4b844d7b859ef34a46962e9af2380287d972e32a2f9b0ff",
        "abf2e84aa1b94e7da4b844d7b859ef34a46962e9af2380287d972e32a2f9b0ff",
    ),
}


PUBLIC_XML_R2082 = {
    "Chopin_op10_no3_p01": (
        "e381f50c7fe4195c152cb2434b40802066b09d263b993c24951b330d4c9e5718",
        "1f48575fdc756ef021eb6b7f1f382d8d57de547fba08bcc29ba06f89985496ed",
    ),
    "Mozart_K331_1st-mov_p01": (
        "8f58b9f80036ce010a7e72ed3c88ffaa0a0dd7c22e07033098e024a4c23c11d6",
        "8f58b9f80036ce010a7e72ed3c88ffaa0a0dd7c22e07033098e024a4c23c11d6",
    ),
}

PUBLIC_XML_R2097 = {
    "Chopin_op10_no3_p01": (
        "e381f50c7fe4195c152cb2434b40802066b09d263b993c24951b330d4c9e5718",
        "e2db8f544cfa65b749b8203724d49a959a07b1e4d4e853349c31edd6d10ee9c3",
    ),
    "Mozart_K331_1st-mov_p01": (
        "8f58b9f80036ce010a7e72ed3c88ffaa0a0dd7c22e07033098e024a4c23c11d6",
        "8f58b9f80036ce010a7e72ed3c88ffaa0a0dd7c22e07033098e024a4c23c11d6",
    ),
}

PUBLIC_XML_R2115 = {
    "Chopin_op10_no3_p01": (
        "1f60668f8e90db97ab8fbcb79db9ffb3a5e5ff6e1983a5c1f7a371f61ed6e3b3",
        "6fcdeb10cdc741e2ad7cabbb0bd9675f3dc6ac430380aeff481ada248a25da17",
    ),
    "Mozart_K331_1st-mov_p01": (
        "02f1dadeaf59b1b099c244425e36161c40506426699072957af3aecd31f2d9f2",
        "02f1dadeaf59b1b099c244425e36161c40506426699072957af3aecd31f2d9f2",
    ),
}

PUBLIC_XML_ACCEPTANCE = {
    "r2076": PUBLIC_XML_R2076, "r2082": PUBLIC_XML_R2082, "r2097": PUBLIC_XML_R2097,
    "r2115": PUBLIC_XML_R2115,
}


class Acceptance(NamedTuple):
    master_sha256: str
    render_sha256: str
    pdf_sha256: str
    mscx_sha256: str
    positioned_rests: int


P02_ACCEPTANCE = {
    "r2070": Acceptance(
        "7de6379c93d1190547734888a320566a1d0a6849b5605b64e69a13fcf42d524d",
        "720355be9dee029786487f3824182dc18c6f5cf52426afcae59266a4a45eab96",
        "c006c4633a2c4733171a8170fc22123f05161c00c4d7b21984fa509b4954403a",
        "1be58677a4ceda2e6a73a2fc055dda793aea986508ac2bce97f205a9bae853c4",
        9,
    ),
    "r2076": Acceptance(
        "fd34dd7be746e76e5b3123366f44a239a2a7d7fc949a38a769ee050caa20e11b",
        "73895f551e07b112d2ec4e77e85082e80dd76432d29152f79b81ae0eb27c07fa",
        "42e364b75a35714ce27c2026dad1c8856f651e9931d773b8f4ad88baac3a6029",
        "9213d8e03dc57ab72f31796c24ad9af26bdefdd8bc9930d90efce202aa92280c",
        10,
    ),
    "r2082": Acceptance(
        "fd34dd7be746e76e5b3123366f44a239a2a7d7fc949a38a769ee050caa20e11b",
        "73895f551e07b112d2ec4e77e85082e80dd76432d29152f79b81ae0eb27c07fa",
        "3a43e580e96fc3350d72ad5beaf7e077c3e61184c5d79589c0d0d70ae4fd9bc7",
        "c771142fe534f9c4fabb4c677a5d73c20a83d61accf72de412efe5fa064f5339",
        10,
    ),
    "r2097": Acceptance(
        "fd34dd7be746e76e5b3123366f44a239a2a7d7fc949a38a769ee050caa20e11b",
        "122567eb093ff01754304f3d9e3a698a68be2f79c56f8548434a37ad48ed35e8",
        "ae3c8d23d1e4c98fecf287a29d22acf06e17cd08e782bccdbbbb526fe218b06f",
        "278e3b3c98bc58a90195b349f4ff2f0227b7610e0a32630abdea09694011a5ca",
        10,
    ),
    "r2115": Acceptance(
        "a019f796ffe951b01f7e181b3aaf4be0d2d5c2d6c9748575c23fd0145791d0bd",
        "e3d943ed5fc3b517002ed708bb7060f3acd3a43c8e5fd728192e501796aae96d",
        "3be339180e16bdc24a13cca99217494e1df1d8f16bb7fb7c2e81cf404c4e876b",
        "e4dc7f1db181dbdc54a86815aba6175a9dadf91a49651bffafd3d1c5b0d84228",
        10,
    ),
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


def prepare(directory, project=STEM, *, midi_only=False):
    # Werner Goebl, The Vienna 4×22 Piano Corpus (mdw, 2017), CC BY 4.0.
    # Archive references and attribution are in docs/THIRD_PARTY_NOTICES.md.
    expected = PUBLIC_INPUTS[project]
    midi_zip = fetch("midi.zip", 875165)
    require(sha256(midi_zip) == MIDI_ARCHIVE_SHA256, "Official MIDI ZIP checksum mismatch")
    with zipfile.ZipFile(io.BytesIO(midi_zip)) as archive:
        midi = archive.read(f"midi/{project}.mid")
    require(sha256(midi) == expected.midi_sha256, f"Original MIDI checksum mismatch: {project}")
    if midi_only:
        require(not (directory / f"{project}.wav").exists(), f"MIDI-only fixture already has WAV: {project}")
        (directory / f"{project}.mid").write_bytes(midi)
        return
    # Fetch only the exact deflate payload for this member in the pinned audio.zip.
    beginning, end = map(int, expected.wav_range.split("-"))
    wav_zip_member = fetch("audio.zip", end - beginning + 1, byte_range=expected.wav_range,
                           archive_length=1295130820)
    inflater = zlib.decompressobj(wbits=-zlib.MAX_WBITS)
    wav = inflater.decompress(wav_zip_member, expected.wav_size + 1)
    require(len(wav) == expected.wav_size and inflater.eof and not inflater.unused_data,
            "Official WAV did not decode as the pinned ZIP member")
    require(sha256(wav) == expected.wav_sha256, f"Original WAV checksum mismatch: {project}")
    (directory / f"{project}.mid").write_bytes(midi)
    (directory / f"{project}.wav").write_bytes(wav)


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


def accepted_gallery_metadata(gallery, revision):
    evidence = gallery.parent / "evidence" / revision / "accepted-release.json"
    metadata = json.loads(evidence.read_bytes())
    require(metadata["revision"] == revision and metadata["version"] == "0.10.1839",
            "Unexpected accepted gallery reference revision")
    return metadata


def verify_gallery(generated, gallery, revision="r2067"):
    expected = {f"{slug}-{revision}.pdf" for slug in GALLERY_SLUGS}
    for label, directory in (("Gallery", gallery), ("Generated", generated)):
        names = {path.name for path in directory.glob(f"*-{revision}.pdf") if path.is_file()}
        require(names == expected,
                f"{label} {revision} PDFs differ from the expected 15 scores "
                f"(missing={len(expected - names)}, extra={len(names - expected)})")
    expected_pages = GALLERY_PAGES
    if revision != "r2067":
        metadata = accepted_gallery_metadata(gallery, revision)
        artifacts = metadata["score_artifacts"]
        references = {record["pdf"]: record["pdf_sha256"] for record in artifacts.values()}
        require(metadata["revision"] == revision and metadata["version"] == "0.10.1839"
                and len(artifacts) == len(expected) and set(references) == expected,
                "Unexpected accepted gallery reference inventory")
        if revision == "r2126":
            expected_pages = sum(row["pdf_pages"] for row in artifacts.values())
            require(expected_pages == metadata["windows_acceptance"]["pdf_pages"],
                    "Accepted gallery page total differs from its manifest")
        for name, reference_sha256 in sorted(references.items()):
            require(sha256((gallery / name).read_bytes()) == reference_sha256,
                    f"Accepted gallery PDF changed: {name}")
    pages = sum(verify_pdf(generated / name, gallery / name, single_page=False) for name in sorted(expected))
    require(pages == expected_pages, f"Expected {expected_pages} gallery pages, checked {pages}")
    return {"passed": True, "scores": len(expected), "pages": pages, "dpi": DPI}


def result_stem(directory, project=STEM):
    runs = [p for p in (directory / "EtuSchlopf-Ergebnisse").glob("Lauf-*") if p.is_dir()]
    require(len(runs) == 1, "Expected exactly one fresh result directory from the packaged EXE")
    return runs[0] / project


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


def verify_native_score(actual, reference, acceptance=P02_ACCEPTANCE["r2070"]):
    require(sha256(reference.read_bytes()) == acceptance.mscx_sha256, "Accepted MSCX reference changed")
    expected = positioned_rests(reference)
    observed = positioned_rests(actual)
    require(len(expected) == acceptance.positioned_rests and expected.keys() == observed.keys(),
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


def verify_inputs(directory, project, midi_only):
    expected = PUBLIC_INPUTS[project]
    require(sha256((directory / f"{project}.mid").read_bytes()) == expected.midi_sha256,
            f"Original MIDI changed during the packaged run: {project}")
    wav = directory / f"{project}.wav"
    if midi_only:
        require(not wav.exists(), f"MIDI-only fixture unexpectedly has WAV: {project}")
        return
    require(sha256(wav.read_bytes()) == expected.wav_sha256,
            f"Original WAV changed during the packaged run: {project}")


def verify_input_form(actual, midi_only):
    report = actual.with_suffix(".result.txt").read_text(encoding="utf-8-sig").splitlines()
    form = "midi_only" if midi_only else "midi_wav"
    available = "false" if midi_only else "true"
    require([line for line in report if line.startswith("ProjectInputForm: ")] == [f"ProjectInputForm: {form}"],
            f"Packaged run did not record the expected input form: {actual.name}")
    require([line for line in report if line.startswith("WavReferenceAvailable: ")]
            == [f"WavReferenceAvailable: {available}"],
            f"Packaged run did not record the expected WAV availability: {actual.name}")
    require(actual.with_suffix(".wav").is_file() != midi_only,
            f"Packaged workspace WAV does not match the input form: {actual.name}")


def p02_acceptance(gallery, revision):
    if revision != "r2126":
        return P02_ACCEPTANCE[revision]
    metadata = accepted_gallery_metadata(gallery, revision)
    art = metadata["score_artifacts"][STEM]
    xml = metadata["public_musicxml_sha256"][STEM]
    require(art["print_source_role"] == "MSCX" and art["pdf_pages"] == 1,
            "Expected accepted one-page p02 with native MSCX")
    return Acceptance(xml[".musicxml"], xml[".render.musicxml"], art["pdf_sha256"],
                      art["print_source_sha256"], metadata["p02_positioned_rests"])


def verify_run(directory, gallery, proof, reopened_pdf, revision="r2070", *, midi_only=False):
    acceptance = p02_acceptance(gallery, revision)
    verify_inputs(directory, STEM, midi_only)
    actual = result_stem(directory)
    if revision in {"r2115", "r2126"}:
        verify_input_form(actual, midi_only)
    require(sha256(actual.with_suffix(".musicxml").read_bytes()) == acceptance.master_sha256,
            "Chopin p02 Master MusicXML differs from the Windows acceptance run")
    require(sha256(actual.with_suffix(".render.musicxml").read_bytes()) == acceptance.render_sha256,
            "Chopin p02 Render MusicXML differs from the Windows acceptance run")
    reference = gallery / f"chopin-op10-no3-p02-{revision}"
    reference_pdf = reference.with_suffix(".pdf")
    require(sha256(reference_pdf.read_bytes()) == acceptance.pdf_sha256, "Accepted PDF reference changed")
    actual_pdf = actual.with_suffix(".pdf")
    native_score = actual.with_suffix(".mscx")
    rest_count = verify_native_score(native_score, reference.with_suffix(".mscx"), acceptance)
    verify_native_receipts(actual.with_suffix(".result.txt"), native_score, actual_pdf)
    verify_pdf(actual_pdf, reference_pdf)
    verify_pdf(reopened_pdf, actual_pdf)
    with proof.open("x", encoding="utf-8", newline="\n") as output:
        result = {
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
        }
        if revision == "r2126":
            result["input_form"] = "midi_only" if midi_only else "midi_wav"
        json.dump(result, output, indent=2)
        output.write("\n")


def verify_public_xml(directory, project, revision="r2076", *, midi_only=False, gallery=None):
    verify_inputs(directory, project, midi_only)
    actual = result_stem(directory, project)
    if revision in {"r2115", "r2126"}:
        verify_input_form(actual, midi_only)
    if revision == "r2126":
        require(gallery is not None, "Missing accepted gallery path")
        xml = accepted_gallery_metadata(gallery, revision)["public_musicxml_sha256"][project]
        master, render = xml[".musicxml"], xml[".render.musicxml"]
    else:
        master, render = PUBLIC_XML_ACCEPTANCE[revision][project]
    for suffix, digest in ((".musicxml", master), (".render.musicxml", render)):
        require(sha256(actual.with_suffix(suffix).read_bytes()) == digest,
                f"{project}{suffix} differs from the Windows acceptance run")
    report = actual.with_suffix(".result.txt").read_text(encoding="utf-8-sig").splitlines()
    require([line for line in report if line.startswith("Ergebnis: ")] == ["Ergebnis: OK"],
            f"Fresh result report does not record success: {project}")
    return {"project": project, "master_matches_acceptance": True, "render_matches_acceptance": True}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    prepare_command = commands.add_parser("prepare")
    prepare_command.add_argument("directory", type=Path)
    prepare_command.add_argument("--project", choices=tuple(PUBLIC_INPUTS), default=STEM)
    prepare_command.add_argument("--midi-only", action="store_true")
    public = commands.add_parser("verify-public-xml")
    public.add_argument("directory", type=Path)
    public.add_argument("project", choices=tuple(PUBLIC_XML_R2076))
    public.add_argument("--revision", choices=(*PUBLIC_XML_ACCEPTANCE, "r2126"), default="r2126")
    public.add_argument("--gallery", type=Path, default=Path(__file__).resolve().parents[2] / "docs/examples")
    public.add_argument("--midi-only", action="store_true")
    verify = commands.add_parser("verify")
    verify.add_argument("directory", type=Path)
    verify.add_argument("gallery", type=Path)
    verify.add_argument("proof", type=Path)
    verify.add_argument("reopened_pdf", type=Path)
    verify.add_argument("--revision", choices=(*P02_ACCEPTANCE, "r2126"), default="r2126")
    verify.add_argument("--midi-only", action="store_true")
    pdf = commands.add_parser("pdf", help="compare one p02 PDF page without downloading or running the EXE")
    pdf.add_argument("actual", type=Path)
    pdf.add_argument("reference", type=Path)
    gallery = commands.add_parser("gallery", help="compare the 15 public PDFs at 144 dpi")
    gallery.add_argument("generated", type=Path)
    gallery.add_argument("reference", type=Path)
    gallery.add_argument("--revision", choices=("r2067", "r2076", "r2082", "r2097", "r2115", "r2126"), default="r2126")
    args = parser.parse_args()
    probe = f"{args.revision} gallery comparison" if args.command == "gallery" else "Chopin p02 probe"
    try:
        if args.command == "prepare":
            prepare(args.directory, args.project, midi_only=args.midi_only)
        elif args.command == "verify-public-xml":
            result = verify_public_xml(args.directory, args.project, args.revision, midi_only=args.midi_only, gallery=args.gallery)
            print(json.dumps(result, separators=(",", ":")))
        elif args.command == "verify":
            verify_run(args.directory, args.gallery, args.proof, args.reopened_pdf, args.revision,
                       midi_only=args.midi_only)
        elif args.command == "pdf":
            verify_pdf(args.actual, args.reference)
            print(f"Chopin p02 PDF is pixel-identical to the gallery at {DPI} dpi")
        else:
            print(json.dumps(verify_gallery(args.generated, args.reference, args.revision), separators=(",", ":")))
    except ProbeError as error:
        parser.exit(1, f"{probe} failed: {error}\n")
    except (OSError, ValueError, KeyError, ImportError, RuntimeError, ElementTree.ParseError,
            zipfile.BadZipFile, zlib.error) as error:
        parser.exit(1, f"{probe} could not complete ({type(error).__name__})\n")


if __name__ == "__main__":
    main()
