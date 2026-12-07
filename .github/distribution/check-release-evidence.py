"""Bind r2128 native evidence locally and check the public draft without publishing."""

import argparse
import csv
import datetime as dt
import hashlib
import io
import json
from pathlib import Path, PurePosixPath, PureWindowsPath
import re
import runpy
import stat
import struct
import subprocess
import zipfile
from zoneinfo import ZoneInfo


HERE = Path(__file__).resolve().parent
PROBE = runpy.run_path(str(HERE / 'verify-p02.py'))
REVISION = PROBE['CURRENT_REVISION']
PARENT_REVISION = 'r2127'
VERSION = '0.10.1839'
TAKE_SHA = '9565689585e202ef70be7d915d30e6aa02c8b995ce705f634f0539d4f42a4615'
GALLERY_EXPORT_SHA256 = '854fd91ea83e69ed2d70f4efe840d26cf335ddc10306d6dcf8cb5127da3539d8'
HEADER = 'ZIP_KIND.txt'
CHANGE_MANIFEST = 'src/build_gate/take_change_class.txt'
REVISED_DOCUMENTS = {'README.md', 'docs/MATHEMATIK.md', 'docs/MATHEMATIK-VOLLKORPUS.md'}
REGISTER_PREVIEW = 'docs/selector_derivation_contract_register_preview.md'
PUBLIC_VARIANTS = REVISED_DOCUMENTS | {REGISTER_PREVIEW, CHANGE_MANIFEST}
PUBLIC_BASE = '074046df10ff480c31b79bede2eab86890762f52'
# The release-only crate manifest is discovered by the build gate in a GitHub checkout.
PUBLIC_ONLY_FILES = {'.github/distribution/Cargo.toml'}
PUBLIC_REASON = 'Ändert die interne Verarbeitung von Takteingaben, Registerplänen, Akkordbindungen und PDF-Seitengeometrie.'
BUILD_FILES = REVISED_DOCUMENTS | {
    REGISTER_PREVIEW, HEADER, 'Cargo.toml', 'Cargo.lock', 'run.cmd', 'strict.cmd', 'rust-toolchain.toml', 'rustfmt.toml',
    'docs/final_notation_checkpoint_preparation_r1460.md',
    'docs/selector_derivation_contract_checkpoint58_preparation.md',
    'docs/selector_derivation_contract_ir14_bound_rest_protection.md',
    'docs/selector_derivation_contract_lower_staff_clef_original_source_envelope_r1252.md',
    'docs/selector_derivation_contract_owned_inner_rest_role.md',
}
BUILD_DIRS = ('src', 'tests', 'tools', 'docs/normative_sources/musicxml')
GALLERY_EVIDENCE = {'README.md', 'score-sha256.txt', 'score-source.tsv'}
RELEASE_EVIDENCE = GALLERY_EVIDENCE | {'accepted-release.json', 'acceptance.txt'}
EXAMPLE = f'EtuSchlopf-Beispiel-{REVISION}.zip'
EXE = f'EtuSchlopf-Windows-x64-{REVISION}.exe'
PROOF = f'Windows-Pruefnachweis-{REVISION}.json'


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def file_digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def source_path(name):
    if not isinstance(name, str):
        raise ValueError("Invalid source path type")
    path = PurePosixPath(name)
    if (
        not path.parts or path.is_absolute() or name != path.as_posix()
        or any(
            part == ".." or part != part.rstrip(" .")
            or re.search(r'[<>:"\\|?*\x00-\x1f]', part)
            for part in path.parts
        )
    ):
        raise ValueError(f"Invalid source path: {name}")
    return path


def public_file(root, name):
    path = root / source_path(name)
    if path.resolve(strict=True) != path or not path.is_file():
        raise ValueError(f"Expected a regular checkout file: {name}")
    return path


def inventory_bytes(hashes):
    return ("sha256\tpath\n" + "".join(
        f"{checksum}\t{name}\n" for name, checksum in sorted(hashes.items())
    )).encode("utf-8")


def fields(data):
    rows = [line.split('=', 1) for line in data.decode('utf-8-sig').splitlines() if line]
    result = dict(rows)
    require(len(rows) == len(result), 'Duplicate evidence field')
    return result


def verify_fields(actual, expected, description):
    for key, value in expected.items():
        require(actual.get(key) == value, f'{description}: {key} must be {value!r}')


def read_zip(archive):
    files = {}
    folded = set()
    for entry in archive.infolist():
        name = entry.filename
        source_path(name)
        require(not entry.is_dir() and stat.S_IFMT(entry.external_attr >> 16) in (0, stat.S_IFREG),
                f'Expected a regular ZIP file entry: {name}')
        require(name.casefold() not in folded, f'Duplicate ZIP file entry: {name}')
        files[name] = archive.read(entry)
        folded.add(name.casefold())
    return files


def acceptance_receipt(receipt):
    values = fields(receipt)
    verify_fields(values, {'schema': '2', 'from_version': VERSION, 'to_version': VERSION,
                           'take_revision': REVISION[1:], 'accepted_zip_sha256': TAKE_SHA},
                  'Acceptance receipt')
    epoch = int(values['accepted_epoch_millis'])
    require(epoch > 0, 'Missing acceptance timestamp')
    return dt.datetime.fromtimestamp(epoch / 1000, tz=ZoneInfo('Europe/Berlin')).date().isoformat()


def stable_mscx(data):
    data = re.sub(rb"(<eid>)[^<]*(</eid>)", rb"\1PROJECT-ID\2", data)
    return re.sub(rb'(<metaTag name="creationDate">)[^<]*(</metaTag>)', rb"\1PROJECT-DATE\2", data)


def compare_outputs(candidate, baseline, projects, probe):
    import pymupdf

    require(pymupdf.VersionBind == "1.26.6", "Use the release checker PyMuPDF 1.26.6")
    result = {}
    for project in sorted(projects):
        for suffix in (".musicxml", ".render.musicxml"):
            name = project + suffix
            require(candidate.read(name) == baseline.read(name), f"MusicXML differs: {name}")
        path = project + ".mscx"
        require((path in candidate.namelist()) == (path in baseline.namelist()), f"MSCX availability differs: {project}")
        if path in baseline.namelist():
            require(stable_mscx(candidate.read(path)) == stable_mscx(baseline.read(path)),
                    f"MSCX engraving changed outside generated IDs/date: {project}")
        with pymupdf.open(stream=candidate.read(project + ".pdf"), filetype="pdf") as actual, \
                pymupdf.open(stream=baseline.read(project + ".pdf"), filetype="pdf") as reference:
            require(actual.page_count == reference.page_count > 0
                    and actual.metadata.get("creator") == reference.metadata.get("creator") == probe["RENDERER_CREATOR"],
                    f"PDF page count or renderer differs: {project}")
            for page in range(reference.page_count):
                probe["verify_page"](actual[page], reference[page], f"{project} page {page + 1}")
            result[project] = actual.page_count
    require(sum(result.values()) == 57, "The 57-page reference corpus differs")
    return result


def native_evidence(export_path, take_path, gallery_path, gallery_export_path):
    require(file_digest(gallery_export_path) == GALLERY_EXPORT_SHA256,
            'The gallery must come from the exact accepted r2127 Windows export')
    require(file_digest(take_path) == TAKE_SHA, f'Expected the distributed {REVISION} package SHA-256')
    export_sha = file_digest(export_path)
    gallery = json.loads(gallery_path.read_bytes())
    verify_fields(gallery, {'revision': REVISION, 'accepted_take_sha256': TAKE_SHA,
                            'assistant_export_sha256': export_sha, 'gallery_revision': PROBE['GALLERY_REVISION'],
                            'gallery_assistant_export_sha256': GALLERY_EXPORT_SHA256}, 'Gallery evidence')
    with zipfile.ZipFile(export_path) as export, zipfile.ZipFile(gallery_export_path) as gallery_export:
        names = export.namelist()
        require(len(names) == len({name.casefold() for name in names}), 'Duplicate export entry')
        lifecycle = fields(export.read('take_lifecycle_handover.txt'))
        verify_fields(lifecycle, {'canonical_verdict': 'accepted', 'take_revision': REVISION[1:],
                                  'candidate_sha256': TAKE_SHA, 'to_version': VERSION}, 'Final Windows lifecycle')
        receipt = export.read(f'accepted-{REVISION}-{TAKE_SHA}.txt')
        require(digest(receipt) == lifecycle['acceptance_sha256']
                and len(receipt) == int(lifecycle['acceptance_bytes']), 'Windows receipt binding differs')
        date_berlin = acceptance_receipt(receipt)
        context = json.loads(export.read('assistant_context.json'))
        verify_fields(context, {'mode': 'corpus_run', 'version': VERSION, 'full_corpus': True,
                                'manifest_valid': True, 'expected_project_count': 15,
                                'project_files_valid': 15, 'project_files_expected': 15}, 'Assistant export')
        require(str(context['final_exit']) == str(context['build_exit']) == str(context['clippy_exit'])
                == str(context['launcher_test_exit']) == '0', 'Windows corpus, build, Clippy and tests must pass')
        tests = re.match(r'^ok\. (\d+) passed; 0 failed; (\d+) ignored;', context['launcher_test_summary'])
        require(tests and int(tests[1]) > 0, 'Missing successful Windows Strict tests')
        kind = fields(export.read('ZIP_KIND.txt'))
        verify_fields(kind, {'kind': 'assistant_export', 'source_snapshot_complete': 'true',
                             'full_corpus': 'true', 'manifest_valid': 'true'}, 'Windows export kind')
        name = kind['source_snapshot_archive']
        require(name == f'EtuSchlopf_v0_10_1839_{REVISION}_unbuilt_source.zip', 'Unexpected native snapshot name')
        snapshot = export.read(f'source_snapshot/{name}')
        snapshot_sha = digest(snapshot)
        require(snapshot_sha == kind['source_snapshot_sha256'], 'Native source snapshot SHA-256 differs')
        snapshot_fields = fields(export.read('source_snapshot/SOURCE_SNAPSHOT.txt'))
        verify_fields(snapshot_fields, {'Revision': REVISION, 'Version': VERSION, 'source_complete': 'true',
                                       'SourceZipSha256': f'sha256:{snapshot_sha}'}, 'Snapshot metadata')
        require(PureWindowsPath(snapshot_fields['SourceRoot']).is_absolute(), 'Expected a native Windows snapshot')
        with zipfile.ZipFile(io.BytesIO(snapshot)) as archive:
            source = read_zip(archive)
        with zipfile.ZipFile(take_path) as archive:
            delivered = read_zip(archive)
        require('Cargo.lock' not in delivered and bool(source['Cargo.lock'])
                and {p: data for p, data in source.items() if p != 'Cargo.lock'} == delivered,
                'Installed source differs from the accepted package outside root Cargo.lock')
        verify_fields(fields(source['ZIP_KIND.txt']), {'revision': REVISION, 'version': VERSION,
                                                      'parent_revision': PARENT_REVISION}, 'Installed source kind')
        corpus = json.loads(export.read('corpus_run_manifest.json'))
        verify_fields(corpus, {'completed': True, 'full_corpus': True, 'expected_project_count': 15,
                              'version': VERSION}, 'Windows corpus manifest')
        projects = {row['project']: row for row in corpus['projects']}
        require(len(projects) == len(corpus['projects']) == 15
                and set(projects) == set(corpus['expected_projects']), 'Unexpected Windows corpus project set')
        for row in projects.values():
            verify_fields(row, {'result_status': 'OK', 'pipeline_exit_code': 0, 'outputs_complete': True,
                                'evidence_mode': 'fresh_generated_after_delete'}, 'Windows project evidence')
            report = export.read(row['result_file']).decode('utf-8-sig').splitlines()
            require('Ergebnis: OK' in report, f'Expected successful Windows result for {row["project"]}')
            if row['project'] in PROBE['PUBLIC_INPUTS']:
                require('ProjectInputForm: midi_wav' in report,
                        f'Expected Windows MIDI+WAV reference for {row["project"]}')
        artifacts = gallery['score_artifacts']
        require(set(artifacts) == set(projects), 'Gallery does not cover the accepted corpus')
        gallery_pages = compare_outputs(export, gallery_export, projects, PROBE)
        for project, artifact in artifacts.items():
            require(artifact['pdf_pages'] == gallery_pages[project], f'Gallery page count differs: {project}')
            require(digest(gallery_export.read(f'{project}.pdf')) == artifact['pdf_sha256'],
                    f'Gallery is not bound to the accepted PDF: {project}')
            suffix = {'MSCX': '.mscx', 'Render': '.render.musicxml', 'Master': '.musicxml'}
            require(digest(gallery_export.read(project + suffix[artifact['print_source_role']])) == artifact['print_source_sha256'],
                    f'Gallery is not bound to the accepted edit source: {project}')
        public_xml = {project: {suffix: digest(export.read(project + suffix))
                                for suffix in ('.musicxml', '.render.musicxml')}
                      for project in PROBE['PUBLIC_INPUTS']}
        require(public_xml == gallery['public_musicxml_sha256'], 'Public MusicXML digests differ from the acceptance')
        p02 = PROBE['STEM']
        rests = PROBE['positioned_rests'](io.BytesIO(export.read(p02 + '.mscx')))
        require(artifacts[p02]['print_source_role'] == 'MSCX' and artifacts[p02]['pdf_pages'] == 1,
                'Expected a one-page accepted p02 with native MSCX')
    acceptance = {'revision': REVISION, 'version': VERSION, 'accepted_take_sha256': TAKE_SHA,
                  'release_tag': f'v{VERSION}-{REVISION}-windows-preview',
                  'acceptance_marker_sha256': digest(receipt), 'native_snapshot_sha256': snapshot_sha,
                  'assistant_export_sha256': export_sha, 'p02_positioned_rests': len(rests),
                  'windows_acceptance': {'scope': 'full_corpus', 'date_berlin': date_berlin,
                                         'projects_passed': 15, 'projects_total': 15, 'final_exit': 0,
                                         'pdf_pages': sum(row['pdf_pages'] for row in artifacts.values()),
                                         'strict_tests_passed': int(tests[1]),
                                         'strict_tests_failed': 0, 'strict_tests_ignored': int(tests[2])}}
    acceptance.update({key: gallery[key] for key in ('score_artifacts', 'gallery_revision', 'gallery_assistant_export_sha256', 'score_sha256_manifest_sha256',
                      'score_source_manifest_sha256', 'public_musicxml_sha256')})
    acceptance['output_comparison'] = {
        'musicxml_files_byte_identical': 2 * len(gallery_pages),
        'pdf_pages_pixel_identical': sum(gallery_pages.values()),
        'raster_dpi': 144,
        'mscx_identity': 'normalized_generated_eid_and_creation_date',
    }
    return acceptance, source, receipt


def check_gallery(repo, acceptance):
    evidence = repo / 'docs/evidence' / REVISION
    artifacts = acceptance['score_artifacts']
    slugs = PROBE['GALLERY_SLUGS']
    require({row['pdf'] for row in artifacts.values()} == {f"{slug}-{PROBE['GALLERY_REVISION']}.pdf" for slug in slugs}
            and len(artifacts) == 15, 'Unexpected gallery score inventory')
    expected_paths = {}
    expected_sources = {}
    for project, row in artifacts.items():
        stem = row['pdf'].removesuffix('.pdf')
        role = row['print_source_role']
        suffix = {'MSCX': '.mscx', 'Render': '.render.musicxml', 'Master': '.musicxml'}[role]
        require(row['print_source'] == stem + suffix and type(row['pdf_pages']) is int and row['pdf_pages'] > 0,
                f'Unexpected gallery path/role or missing page count: {stem}')
        expected_paths[f'../../examples/{row["pdf"]}'] = row['pdf_sha256']
        expected_paths[f'../../examples/{row["print_source"]}'] = row['print_source_sha256']
        expected_paths[f'../../images/{stem}-seite1.png'] = None
        expected_sources[project] = (role, project + suffix, row['print_source'], row['print_source_sha256'])
    require(sum(row['pdf_pages'] for row in artifacts.values()) == acceptance['windows_acceptance']['pdf_pages'],
            'Gallery page total does not match the acceptance')
    sums = evidence / 'score-sha256.txt'
    sources = evidence / 'score-source.tsv'
    require(file_digest(sums) == acceptance['score_sha256_manifest_sha256']
            and file_digest(sources) == acceptance['score_source_manifest_sha256'], 'Gallery manifest SHA-256 differs')
    with sources.open(encoding='utf-8', newline='') as stream:
        rows = list(csv.DictReader(stream, delimiter='\t'))
    observed_sources = {row['Stück']: (row['Typ'], row['Exportdatei'], row['Galeriedatei'], row['SHA-256'])
                        for row in rows}
    require(len(rows) == 15 and observed_sources == expected_sources, 'Gallery source mapping differs')
    observed = set()
    for line in sums.read_text(encoding='utf-8').splitlines():
        expected, path = line.split('  ', 1)
        require(path in expected_paths and path not in observed, f'Invalid or repeated gallery path: {path}')
        require(expected_paths[path] is None or expected_paths[path] == expected, f'Accepted artifact SHA-256 differs: {path}')
        name = 'docs/' + path.removeprefix('../../')
        require(file_digest(public_file(repo, name)) == expected, f'Gallery file SHA-256 differs: {path}')
        observed.add(path)
    require(observed == expected_paths.keys() and len(observed) == 45, 'Incomplete gallery checksums')


def build_inputs(repo):
    names = BUILD_FILES | PUBLIC_ONLY_FILES
    for directory in BUILD_DIRS:
        root = repo / directory
        require(root.resolve(strict=True) == root and root.is_dir(), f'Missing build directory: {directory}')
        for path in root.rglob('*'):
            require(not path.is_symlink(), f'Unexpected symlink in build inputs: {path}')
            if path.is_file():
                names.add(path.relative_to(repo).as_posix())
    return {name: file_digest(public_file(repo, name)) for name in sorted(names)}


def change_row(name, data, kind='modified'):
    value = 0xcbf29ce484222325
    for byte in data:
        value = ((value ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    return f'change={kind}|{name}|fnv64:{value:016x}\n'.encode('ascii')


def public_manifest(source, public_documents):
    rows = source[CHANGE_MANIFEST].splitlines(keepends=True)
    for name in sorted(REVISED_DOCUMENTS | {REGISTER_PREVIEW}):
        edited = public_documents[name]
        if edited == source[name]:
            continue
        path_segment = ("|" + name + "|").encode("ascii")
        existing = [(i, line) for i, line in enumerate(rows)
                    if line.startswith(b"change=") and path_segment in line]
        require(len(existing) < 2, f"Repeated public documentation manifest row: {name}")
        if existing:
            i, line = existing[0]
            kind = line.split(b"|", 1)[0].split(b"=", 1)[1].decode("ascii")
            require(kind in {"added", "modified"} and line == change_row(name, source[name], kind),
                    f"Unexpected native documentation manifest row: {name}")
            rows[i] = change_row(name, edited, kind)
        else:
            rows.append(change_row(name, edited))
    return b"".join(rows)


def validate_native_inputs(repo, source, public):
    native = {name for name in source if name in BUILD_FILES or name.startswith(tuple(d + '/' for d in BUILD_DIRS))}
    require(native == set(public) - PUBLIC_ONLY_FILES, 'Public and native build inputs have different coverage')
    for name in PUBLIC_ONLY_FILES:
        previous = subprocess.check_output(['git', '-C', str(repo), 'cat-file', 'blob', f'{PUBLIC_BASE}:{name}'])
        require(digest(previous) == public[name], f'Release-only input differs from the verified public baseline: {name}')
    for name in native - PUBLIC_VARIANTS:
        if digest(source[name]) == public[name]:
            continue
        require(name.startswith('tools/') and name.endswith('.md'), f'Build input differs from native acceptance: {name}')
        # A few public tool manuals already existed in this edition at the previous public commit.
        previous = subprocess.check_output(['git', '-C', str(repo), 'cat-file', 'blob', f'{PUBLIC_BASE}:{name}'])
        require(digest(previous) == public[name], f'Tool manual differs from the verified public baseline: {name}')

    public_documents = {name: public_file(repo, name).read_bytes()
                        for name in REVISED_DOCUMENTS | {REGISTER_PREVIEW}}
    require(public_file(repo, CHANGE_MANIFEST).read_bytes() == public_manifest(source, public_documents),
            'The public change manifest must bind the edited documents')


def check_evidence_directory(directory, expected):
    entries = list(directory.iterdir())
    require(all(p.is_file() and not p.is_symlink() for p in entries)
            and {p.name for p in entries} == expected,
            'Unexpected files in the public evidence directory')


def prepare_local(export, take, gallery, repo, gallery_export):
    acceptance, source, receipt = native_evidence(export, take, gallery, gallery_export)
    checksums = {name: digest(data) for name, data in source.items()}
    public = build_inputs(repo)
    validate_native_inputs(repo, source, public)
    acceptance['inventory_sha256'] = digest(inventory_bytes(checksums))
    acceptance['build_inventory_sha256'] = digest(inventory_bytes(public))
    check_gallery(repo, acceptance)
    evidence = repo / 'docs/evidence' / REVISION
    outputs = [evidence / name for name in ('accepted-release.json', 'acceptance.txt')]
    check_evidence_directory(evidence, GALLERY_EVIDENCE)
    metadata = (json.dumps(acceptance, ensure_ascii=False, indent=2) + '\n').encode('utf-8')
    created = []
    try:
        for path, data in zip(outputs, (metadata, receipt)):
            with path.open('xb') as stream:
                created.append(path)
                stream.write(data)
    except BaseException:
        for path in created:
            path.unlink()
        raise
    print(f'Accepted metadata SHA-256: {digest(metadata)}')


def check_build_inputs(repo, metadata_sha):
    evidence = repo / 'docs/evidence' / REVISION
    check_evidence_directory(evidence, RELEASE_EVIDENCE)
    metadata = (evidence / 'accepted-release.json').read_bytes()
    require(re.fullmatch(r'[0-9a-f]{64}', metadata_sha) and digest(metadata) == metadata_sha,
            'Accepted metadata must match the independently verified SHA-256')
    accepted = json.loads(metadata)
    inputs = build_inputs(repo)
    require(digest(inventory_bytes(inputs)) == accepted['build_inventory_sha256'],
            'Public build inputs differ from the locally verified release')
    return accepted


def check_checkout(repo, metadata_sha):
    evidence = repo / 'docs/evidence' / REVISION
    accepted = check_build_inputs(repo, metadata_sha)
    verify_fields(accepted, {'revision': REVISION, 'version': VERSION, 'accepted_take_sha256': TAKE_SHA,
                             'release_tag': f'v{VERSION}-{REVISION}-windows-preview',
                             'gallery_assistant_export_sha256': GALLERY_EXPORT_SHA256,
                             'gallery_revision': PROBE['GALLERY_REVISION']}, 'Pinned release evidence')
    receipt = (evidence / 'acceptance.txt').read_bytes()
    require(digest(receipt) == accepted['acceptance_marker_sha256'], 'Windows receipt SHA-256 differs')
    date = acceptance_receipt(receipt)
    verify_fields(accepted['windows_acceptance'], {'scope': 'full_corpus', 'date_berlin': date,
                  'projects_passed': 15, 'projects_total': 15, 'final_exit': 0, 'strict_tests_failed': 0},
                  'Windows corpus receipt')
    require(accepted['windows_acceptance']['strict_tests_passed'] > 0, 'Windows Strict test count missing')
    require((evidence / 'README.md').is_file(), 'Missing Windows full-corpus evidence page')
    verify_fields(accepted['output_comparison'], {
        'musicxml_files_byte_identical': 30,
        'pdf_pages_pixel_identical': 57,
        'raster_dpi': 144,
        'mscx_identity': 'normalized_generated_eid_and_creation_date',
    }, 'Windows output equivalence')
    check_gallery(repo, accepted)
    print(f'Verified {REVISION} public build, native inventory, Windows receipt and 45 gallery files.')
    return accepted


def check_downloads(repo, metadata_sha, dist, commit):
    require(re.fullmatch(r'[0-9a-f]{40}', commit), 'Expected the exact build commit')
    metadata = (repo / 'docs/evidence' / REVISION / 'accepted-release.json').read_bytes()
    require(digest(metadata) == metadata_sha, 'Accepted metadata SHA-256 differs')
    accepted = json.loads(metadata)
    files = {path.name for path in dist.iterdir()}
    require(files == {EXE, EXAMPLE, PROOF, 'SHA256SUMS.txt'}, 'Unexpected download file set')
    sums = (dist / 'SHA256SUMS.txt').read_text(encoding='ascii').splitlines()
    expected_sums = [f'{file_digest(dist / name)}  {name}' for name in (EXE, EXAMPLE, PROOF)]
    require(sorted(sums) == sorted(expected_sums), 'Downloaded file SHA-256 differs')
    proof = json.loads((dist / PROOF).read_bytes())
    verify_fields(proof, {'revision': REVISION, 'source_commit': commit, 'release_tag': accepted['release_tag'],
                          'accepted_metadata_sha256': metadata_sha, 'accepted_take_sha256': TAKE_SHA,
                          'source_sha256': accepted['inventory_sha256'],
                          'build_inventory_sha256': accepted['build_inventory_sha256'],
                          'native_snapshot_sha256': accepted['native_snapshot_sha256'],
                          'acceptance_marker_sha256': accepted['acceptance_marker_sha256'],
                          'assistant_export_sha256': accepted['assistant_export_sha256'],
                          'gallery_assistant_export_sha256': accepted['gallery_assistant_export_sha256'],
                          'gallery_revision': accepted['gallery_revision'],
                          'full_corpus_evidence': f'https://github.com/Funcry241/EtuSchlopf/blob/{commit}/docs/evidence/{REVISION}/README.md'},
                  'Download evidence identity')
    require(proof['downloads_sha256'] == {name: file_digest(dist / name) for name in (EXE, EXAMPLE)},
            'Proof does not bind the EXE and example download')
    build = proof['build_environment']
    verify_fields(build, {'runner': 'windows-2025', 'architecture': 'X64', 'engine_profile': 'strict',
                          'wrapper_profile': 'release, crt-static', 'renderer': 'MuseScore Studio 4.7.5'},
                  'Windows build environment')
    require(build['compiler'][0].startswith('rustc 1.98.0 ')
            and 'host: x86_64-pc-windows-msvc' in build['compiler'], 'Wrong build compiler or target')
    verify_fields(proof['gallery'], {'passed': True, 'scores': 15, 'dpi': 144,
                                    'pages': accepted['windows_acceptance']['pdf_pages']}, 'Gallery reproduction')
    checks = proof['engine_recheck']
    expected_projects = list(PROBE['PUBLIC_INPUTS'])
    verify_fields(checks, {'scope': 'public_fixture_subset', 'projects': expected_projects,
                          'master_render_files_compared': 12, 'projects_in_accepted_windows_corpus': 15},
                  'Portable EXE probe scope')
    require(set(checks['input_forms']) == {'midi_only', 'midi_wav'}, 'Missing an EXE audio-mode probe')
    for input_form, values in checks['input_forms'].items():
        expected_p02 = dict.fromkeys(('passed', 'master_matches_acceptance', 'render_matches_acceptance',
                                     'pdf_pixels_match_acceptance', 'native_output_receipts_match',
                                     'reopened_native_pdf_pixels_match'), True)
        expected_p02.update(project=PROBE['STEM'], input_form=input_form, pdf_dpi=144, pdf_pages=1,
                            native_positioned_rests=accepted['p02_positioned_rests'])
        verify_fields(values['p02'], expected_p02, f'Portable EXE probe {input_form}')
        require(values['additional_xml_results'] == [dict(project=project, master_matches_acceptance=True,
                                                         render_matches_acceptance=True)
                                                     for project in expected_projects[1:]],
                f'Incomplete additional public XML checks: {input_form}')
    image = (dist / EXE).read_bytes()
    require(image[:2] == b'MZ' and len(image) >= 64, 'Expected a Windows executable')
    offset = struct.unpack_from('<I', image, 0x3c)[0]
    require(offset + 26 <= len(image) and image[offset:offset + 6] == b'PE\x00\x00\x64\x86'
            and image[offset + 24:offset + 26] == b'\x0b\x02', 'Expected a Windows x64 PE32+ executable')
    with zipfile.ZipFile(dist / EXAMPLE) as example:
        require(sorted(example.namelist()) == ['Beispiel.mid', 'Beispiel.pdf', 'Beispiel.wav'],
                'Start example must contain exactly the MIDI, WAV and fresh PDF')
        require(all(example.read(name).startswith(header) for name, header in
                    [('Beispiel.mid', b'MThd'), ('Beispiel.wav', b'RIFF'), ('Beispiel.pdf', b'%PDF-')]),
                'Unexpected example MIDI/WAV/PDF bytes')
    print(f'{REVISION} portable EXE, example, proof and checksums match the verified build.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    bind = commands.add_parser('bind', help='Check a local Windows export and bind release evidence')
    for argument in ('export', 'take', 'gallery', 'repo'):
        bind.add_argument(argument, type=Path)
    bind.add_argument('--gallery-export', type=Path, required=True)
    check = commands.add_parser('check', help='Verify accepted evidence without the private Windows export')
    check.add_argument('repo', type=Path)
    check.add_argument('metadata_sha256')
    inputs = commands.add_parser('build-inputs', help='Verify the exact public checkout used by Cargo')
    inputs.add_argument('repo', type=Path)
    inputs.add_argument('metadata_sha256')
    downloads = commands.add_parser('downloads', help='Verify the four built or downloaded release files')
    downloads.add_argument('repo', type=Path)
    downloads.add_argument('metadata_sha256')
    downloads.add_argument('directory', type=Path)
    downloads.add_argument('source_commit')
    args = parser.parse_args()
    try:
        if args.command == 'bind':
            prepare_local(args.export, args.take, args.gallery, args.repo.resolve(strict=True), args.gallery_export)
        elif args.command == 'build-inputs':
            check_build_inputs(args.repo.resolve(strict=True), args.metadata_sha256)
        elif args.command == 'check':
            check_checkout(args.repo.resolve(strict=True), args.metadata_sha256)
        else:
            check_downloads(args.repo.resolve(strict=True), args.metadata_sha256, args.directory, args.source_commit)
    except (OSError, subprocess.CalledProcessError, KeyError, ValueError, TypeError, zipfile.BadZipFile, PROBE['ProbeError']) as error:
        parser.exit(1, f'{REVISION} Windows evidence check failed: {error}\n')


if __name__ == '__main__':
    main()
