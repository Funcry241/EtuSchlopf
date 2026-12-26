from pathlib import Path
import re

def revision():
    lines = (Path(__file__).resolve().parents[1] / 'ZIP_KIND.txt').read_text(encoding='utf-8').splitlines()
    tags = [s.removeprefix('revision=') for s in lines if s.startswith('revision=')]
    if len(tags) != 1 or not re.fullmatch(r'r[0-9]+', tags[0]):
        raise ValueError('Ungültige Take-Revision')
    return tags[0]

REV = revision()
NAME = f'EtuSchlopf-Windows-x64-{REV}'

if __name__ == "__main__":
    print(REV)
