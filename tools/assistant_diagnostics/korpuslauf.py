"""Frischer MIDI-Lauf mit dem eigenen Drucker. Keine vorhandene Ausgabe übernehmen."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
import shutil
import subprocess
import sys


def inputs(folder, count):
    files = sorted(folder.glob('*.mid'))
    if count < 1 or len(files) != count:
        raise ValueError(f'{len(files)} statt {count} MIDI-Dateien in {folder}')
    if len({p.stem.casefold() for p in files}) != count:
        raise ValueError('Mehrdeutige Dateinamen')
    return files


def run(binary, folder, out, count=16, jobs=1):
    binary = binary.resolve(strict=True)
    files = inputs(folder, count)
    if jobs < 1:
        raise ValueError('Mindestens ein Prozess erforderlich')
    out.mkdir(parents=True, exist_ok=False)
    shutil.copytree(Path(__file__).resolve().parents[2] / 'docs', out / 'docs')

    def render(src):
        dst = out / src.name
        shutil.copyfile(src, dst)
        digest = sha256(dst.read_bytes()).digest()
        with (out / (src.stem + '.log')).open('wb') as log:
            result = subprocess.run([str(binary), src.stem], cwd=out, stdout=log,
                                    stderr=subprocess.STDOUT, check=False)
        if result.returncode or sha256(dst.read_bytes()).digest() != digest:
            return src.stem
        if not all((out / (src.stem + ext)).is_file() for ext in
                   ('.pdf', '.result.txt', '.musicxml', '.render.musicxml')):
            return src.stem
        return None

    with ThreadPoolExecutor(max_workers=jobs) as pool:
        errors = [name for name in pool.map(render, files) if name]
    print(f'Druck {count-len(errors)}/{count}', *errors)
    return int(bool(errors))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('programm', 'midi', 'ziel'):
        parser.add_argument(key, type=Path)
    parser.add_argument('--anzahl', type=int, default=16)
    parser.add_argument('--jobs', type=int, default=1)
    args = parser.parse_args()
    try:
        sys.exit(run(args.programm, args.midi, args.ziel, args.anzahl, args.jobs))
    except (OSError, ValueError) as error:
        sys.exit(str(error))
