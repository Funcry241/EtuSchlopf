"""Reconstruct the accepted r2063 build tree from already public inputs."""

import argparse
from hashlib import sha256
from io import BytesIO
from pathlib import Path
from shutil import rmtree
from zipfile import BadZipFile, ZipFile


BASE_EVIDENCE = Path("docs/evidence/r2058")
BASE_INVENTORY_SHA256 = "b8498587e8b9c0c89a5fd5c69a4a0c08910e396b58852ba033ad22d9b2945fc4"
BASE_DOCUMENTS_SHA256 = "89301cf79e5cb35ec2b8282c314421f176d5d4aef86dd7b969d4a6865fe5fd7b"
R2063_SOURCE_SHA256 = "6ef80034b7d752d28648f300cfddd82f48d827b61e4991be1c80292935238ca4"
R2063_ADDED_PATHS = {
    "docs/selector_derivation_contract_bound_chromatic_chord_third.md",
    "docs/selector_derivation_contract_bound_chromatic_chord_third_implementation.md",
    "docs/selector_derivation_contract_bound_dominant_continuation_implementation.md",
    "docs/selector_derivation_contract_bound_voice_entry_rest_height.md",
    "tests/unit/bound_augmented_sixth_spelling.rs",
    "tests/unit/bound_secondary_dominant_spelling.rs",
}
INVENTORY_HEADER = "sha256\tpath"


def read_pinned(path: Path, expected_digest: str) -> bytes:
    payload = path.read_bytes()
    if sha256(payload).hexdigest() != expected_digest:
        raise ValueError(f"Checksum mismatch for the historical {path.name}")
    return payload


def verified_files(public: Path) -> dict[str, bytes]:
    evidence = public / BASE_EVIDENCE
    inventory = read_pinned(evidence / "accepted-source.tsv", BASE_INVENTORY_SHA256)
    header, *rows = inventory.decode("utf-8").splitlines()
    # The pinned historical inventory supplies the original, validated path set.
    base_paths = {row.split("\t", 1)[1] for row in rows}
    if header != INVENTORY_HEADER or len(rows) != 2356 or len(base_paths) != len(rows):
        raise ValueError("Unexpected historical source inventory")
    paths = base_paths | R2063_ADDED_PATHS
    if len(paths) != 2362:
        raise ValueError("Unexpected r2063 source inventory size")

    documents = read_pinned(evidence / "native-documents.zip", BASE_DOCUMENTS_SHA256)
    with ZipFile(BytesIO(documents)) as archive:
        entries = archive.namelist()
        projected_paths = set(entries)
        if len(projected_paths) != len(entries) or not projected_paths <= base_paths:
            raise ValueError("Unexpected historical document projection")
        # All other paths come from the public checkout. Git attributes preserve bytes.
        files = {
            name: archive.read(name) if name in projected_paths else (public / name).read_bytes()
            for name in sorted(paths)
        }

    source_digest = sha256(f"{INVENTORY_HEADER}\n".encode("utf-8"))
    for name, payload in files.items():
        source_digest.update(f"{sha256(payload).hexdigest()}\t{name}\n".encode("utf-8"))
    if source_digest.hexdigest() != R2063_SOURCE_SHA256:
        raise ValueError("Source content differs from the accepted r2063 inventory checksum")
    return files


def prepare(public: Path, build: Path) -> None:
    files = verified_files(public)
    build.mkdir()
    try:
        for name, payload in files.items():
            destination = build / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(payload)
    except BaseException:
        rmtree(build, ignore_errors=True)
        raise
    print(f"Verified {len(files)} accepted r2063 source files. SHA-256: {R2063_SOURCE_SHA256}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("public", type=Path, help="Public Git checkout rooted at r2063")
    parser.add_argument("build", type=Path, help="New, empty path for the native build tree")
    args = parser.parse_args()
    try:
        prepare(args.public, args.build)
    except (OSError, BadZipFile):
        parser.exit(1, "Could not read the pinned source inputs or materialize a new build tree.\n")
    except ValueError as error:
        parser.exit(1, f"{error}\n")
