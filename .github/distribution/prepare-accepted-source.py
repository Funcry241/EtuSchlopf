"""Reconstruct the accepted engine source for the Windows release build."""
import argparse
from hashlib import sha256
import json
from pathlib import Path, PurePosixPath
import re
import stat
from zipfile import ZIP_DEFLATED, ZipFile


INVENTORY_HEADER = "sha256\tpath"
PUBLIC_BASE_REVISION = "r2070"
PUBLIC_BASE_SHA256 = "b97f01be614cc8cc36135831bf19cbb1bcbdfe6e7aecf884839461e9ccb6bd6e"
R2076_ADDED_PATHS = {
    "docs/selector_derivation_contract_bound_aligned_half_spelling_implementation.md",
    "docs/selector_derivation_contract_native_contiguous_rest_run_implementation.md",
    "docs/selector_derivation_contract_native_independent_rest_placement_implementation.md",
    "docs/selector_derivation_contract_native_rest_voice_onset_binding.md",
}


def digest(payload):
    return sha256(payload).hexdigest()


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


def read_inventory(public, revision, checksum):
    inventory = public_file(public, f"docs/evidence/{revision}/accepted-source.tsv").read_bytes()
    if digest(inventory) != checksum:
        raise ValueError("Unexpected accepted-source inventory checksum")
    header, *rows = inventory.decode("utf8").splitlines()
    if header != INVENTORY_HEADER:
        raise ValueError("Unexpected accepted-source inventory header")

    entries = {}
    folded = set()
    for row in rows:
        expected, name = row.split("\t")
        source_path(name)
        if not re.fullmatch(r"[0-9a-f]{64}", expected) or name.casefold() in folded:
            raise ValueError(f"Invalid or duplicate inventory entry: {name}")
        entries[name] = expected
        folded.add(name.casefold())
    return entries


def projected_names(public, revision, projection):
    if (
        revision != "r2076" or not isinstance(projection, dict)
        or projection.get("base_revision") != PUBLIC_BASE_REVISION
        or projection.get("base_inventory_sha256") != PUBLIC_BASE_SHA256
    ):
        raise ValueError("Unexpected public inventory projection base")
    baseline = read_inventory(public, PUBLIC_BASE_REVISION, PUBLIC_BASE_SHA256)
    added = projection.get("added_paths")
    if not isinstance(added, list) or len(added) != len(R2076_ADDED_PATHS):
        raise ValueError("Unexpected r2076 projection path count")
    for name in added:
        source_path(name)
    if set(added) != R2076_ADDED_PATHS or len(baseline) != 2372:
        raise ValueError("Unexpected r2076 public inventory projection")
    names = sorted([*baseline, *added])
    if len({name.casefold() for name in names}) != len(names):
        raise ValueError("Duplicate path in the projected accepted-source inventory")
    return names


def inventory_bytes(hashes):
    return (INVENTORY_HEADER + "\n" + "".join(
        f"{checksum}\t{name}\n" for name, checksum in sorted(hashes.items())
    )).encode("utf-8")


RELEASE_PUBLIC_DOCUMENTS = {
    "README.md",
    "docs/MATHEMATIK.md",
    "docs/README.md",
    "docs/THIRD_PARTY_NOTICES.md",
    "docs/assistant_memory/050_aktueller_stand.md",
    "docs/community/repository_description.txt",
}
R2097_FERMATE_DOCUMENTS = {
    "docs/ACCESSIBILITY.md",
    "docs/CODE_OF_CONDUCT.md",
    "docs/CONTRIBUTING.md",
    "docs/MATHEMATIK-VOLLKORPUS.md",
    "docs/SECURITY.md",
    "docs/community/GITHUB_PUBLISHING.md",
    "tools/assistant_diagnostics/DIAGNOSE_CHECKLISTE.md",
    "tools/assistant_diagnostics/README.md",
    "tools/assistant_diagnostics/engraving_check/README.md",
    "tools/satzfix_renderer/README.md",
}
R2115_PUBLIC_DOCUMENTS = RELEASE_PUBLIC_DOCUMENTS | R2097_FERMATE_DOCUMENTS | {
    "docs/assistant_memory/020_architecture_essence_v0.md",
    "docs/license_inventory.json",
    "docs/license_inventory.md",
}
TAKE_CHANGE_CLASS = "src/build_gate/take_change_class.txt"


def verified_r2097_change_class(public, expected_checksum, math_public):
    evidence = "docs/evidence/r2097"
    original = public_file(public, f"{evidence}/accepted-take-change-class.txt").read_bytes()
    if digest(original) != expected_checksum:
        raise ValueError("The original r2097 take-change-class differs from the accepted inventory")

    # This release keeps the public Math page. Rebind only its exact installed checksum.
    old_line = b"change=modified|docs/MATHEMATIK.md|fnv64:ed4e0d73c6927e00\n"
    if original.splitlines(keepends=True).count(old_line) != 1:
        raise ValueError("Expected the single accepted r2097 Math change")
    value = 0xcbf29ce484222325
    for byte in math_public:
        value = ((value ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    new_line = f"change=modified|docs/MATHEMATIK.md|fnv64:{value:016x}\n".encode("ascii")
    installed = public_file(public, TAKE_CHANGE_CLASS).read_bytes()
    if installed != original.replace(old_line, new_line, 1):
        raise ValueError("The public r2097 change list must differ only in the Math checksum")
    difference = public_file(public, f"{evidence}/public-math-change-class.diff").read_bytes()
    if difference != b"-" + old_line + b"+" + new_line:
        raise ValueError("The public r2097 Math checksum diff is incorrect")
    return installed


def verified_public_files(public, revision, expected, substitutions):
    allowed_documents = RELEASE_PUBLIC_DOCUMENTS
    if revision == "r2097":
        allowed_documents = RELEASE_PUBLIC_DOCUMENTS | R2097_FERMATE_DOCUMENTS
    elif revision == "r2115":
        allowed_documents = R2115_PUBLIC_DOCUMENTS
    if (revision not in {"r2082", "r2097", "r2115"} or expected is None
            or not isinstance(substitutions, dict)
            or set(substitutions) != allowed_documents
            or not substitutions.keys() <= expected.keys()):
        raise ValueError("Unexpected public document substitutions")
    files = {}
    for name, expected_checksum in expected.items():
        if revision == "r2097" and name == TAKE_CHANGE_CLASS:
            continue
        payload = public_file(public, name).read_bytes()
        if digest(payload) != substitutions.get(name, expected_checksum):
            raise ValueError(f"Accepted-source checksum mismatch: {name}")
        files[name] = payload
    if revision == "r2097":
        files[TAKE_CHANGE_CLASS] = verified_r2097_change_class(
            public, expected[TAKE_CHANGE_CLASS], files["docs/MATHEMATIK.md"],
        )
    return files


def validated_files(public, revision):
    if not re.fullmatch(r"r[0-9]+", revision):
        raise ValueError("Revision must have the form r<number>")
    public = public.resolve(strict=True)
    evidence = f"docs/evidence/{revision}"
    metadata = json.loads(public_file(public, f"{evidence}/accepted-release.json").read_bytes())
    if metadata["version"] != "0.10.1839" or metadata["revision"] != revision:
        raise ValueError("Windows evidence targets an unexpected source revision")
    for key in (
        "accepted_take_sha256", "native_snapshot_sha256", "inventory_sha256",
        "cargo_lock_sha256",
    ):
        if not re.fullmatch(r"[0-9a-f]{64}", metadata[key]):
            raise ValueError(f"Missing or invalid accepted-source digest: {key}")

    expected = None
    if "source_inventory_projection" in metadata:
        names = projected_names(public, revision, metadata["source_inventory_projection"])
    else:
        expected = read_inventory(public, revision, metadata["inventory_sha256"])
        names = list(expected)
    if len(names) != metadata["source_file_count"]:
        raise ValueError("Unexpected accepted-source inventory coverage")

    if "public_document_substitutions" in metadata:
        files = verified_public_files(
            public, revision, expected, metadata["public_document_substitutions"],
        )
    else:
        documents = public_file(public, f"{evidence}/native-documents.zip")
        if digest(documents.read_bytes()) != metadata["native_documents_sha256"]:
            raise ValueError("Unexpected native-documents checksum")

        files = {}
        observed = {}
        with ZipFile(documents) as native:
            projected = set()
            folded = set()
            for member in native.infolist():
                name = member.filename
                source_path(name)
                if member.is_dir() or stat.S_IFMT(member.external_attr >> 16) not in (0, stat.S_IFREG):
                    raise ValueError(f"Expected a regular native document: {name}")
                if name.casefold() in folded:
                    raise ValueError("Duplicate path in native-documents archive")
                projected.add(name)
                folded.add(name.casefold())
            if not projected.issubset(names):
                raise ValueError("Native documents lie outside the accepted-source inventory")

            for name in names:
                payload = native.read(name) if name in projected else public_file(public, name).read_bytes()
                checksum = digest(payload)
                if expected is not None and checksum != expected[name]:
                    raise ValueError(f"Accepted-source checksum mismatch: {name}")
                files[name] = payload
                observed[name] = checksum

        if expected is None and digest(inventory_bytes(observed)) != metadata["inventory_sha256"]:
            raise ValueError("Projected accepted-source inventory checksum mismatch")

    if digest(files["Cargo.lock"]) != metadata["cargo_lock_sha256"]:
        raise ValueError("Unexpected accepted Cargo.lock checksum")
    kind = dict(line.split("=", 1) for line in files["ZIP_KIND.txt"].decode().splitlines() if line)
    if kind.get("revision") != revision or kind.get("version") != metadata["version"]:
        raise ValueError("Verified source has the wrong release identity")
    print(f"Verified {len(files)} accepted {revision} source files: {metadata['inventory_sha256']}")
    return files


def prepare(public, build, downloads, revision):
    files = validated_files(public, revision)
    if build.exists() or downloads.exists():
        raise FileExistsError("Use empty paths for the assembled build and download")
    build.mkdir()
    downloads.mkdir()
    with ZipFile(downloads / f"EtuSchlopf-{revision}-source.zip", "w", ZIP_DEFLATED) as archive:
        for name, payload in files.items():
            destination = build / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(payload)
            archive.writestr(name, payload)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("public", type=Path, help="Public checkout with the accepted source evidence")
    parser.add_argument("build", type=Path, help="New native build directory")
    parser.add_argument("downloads", type=Path, help="New source archive directory")
    parser.add_argument("--revision", required=True, help="Accepted source revision, for example r2020")
    args = parser.parse_args()
    prepare(args.public, args.build, args.downloads, args.revision)
