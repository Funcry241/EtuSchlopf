"""Vergleiche zwei Druckläufe. Ausgabe nur für Unterschiede und Fehler."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET

from korpuslauf import inputs

TYPES = ('.mid', '.musicxml', '.render.musicxml', '.pdf')


def digest(data):
    return hashlib.sha256(data).hexdigest()


def check_identity(name, files, text):
    titles = []
    for ext in TYPES[1:3]:
        root = ET.fromstring(files[ext])
        if root.tag.split('}')[-1] not in ('score-partwise', 'score-timewise'):
            raise ValueError(f'Ungültiges MusicXML {ext}')
        values = root.findall('{*}movement-title')
        if len(values) != 1 or not (values[0].text or '').strip():
            raise ValueError(f'Kein eindeutiger Werktitel in {ext}')
        titles.append(values[0].text)
    lines = text.splitlines()
    header = [line for line in lines if line.startswith(('Partitur: ', 'Ergebnis: '))]
    if ('Project: ' + name not in lines or titles[0] != titles[1]
            or header.count('Partitur: ' + name) != 1
            or 'Ergebnis: OK' not in header or len(header) != 2):
        raise ValueError('Projekt, Werktitel oder Ergebnis im Laufbericht falsch')


def inspect(folder, name, fitz):
    files = {ext: (folder / (name + ext)).read_bytes() for ext in TYPES}
    if not files['.mid'].startswith(b'MThd'):
        raise ValueError('MIDI-Kopf fehlt')
    row = {ext: digest(data) for ext, data in files.items()}
    text = (folder / (name + '.result.txt')).read_text(encoding='utf-8-sig')
    check_identity(name, files, text)
    found = re.search(r'^Blocker: 0 \| Warnungen: 0 \| Hinweise: (\d+)$', text, re.M)
    if not found:
        raise ValueError('Blocker, Warnung oder unvollständiger Laufbericht')
    row['Hinweise'] = int(found[1])
    fingerprint = f"PdfFileSha256 {row['.pdf']}; PdfBytes {len(files['.pdf'])};"
    if 'PDF-Datei-Fingerprint: ' + fingerprint not in text:
        raise ValueError('Laufbericht und PDF passen nicht zusammen')
    with fitz.open(stream=files['.pdf'], filetype='pdf') as doc:
        if not len(doc) or doc.is_repaired or doc.needs_pass:
            raise ValueError('PDF beschädigt oder gesperrt')
        pages = []
        for page in doc:
            pix = page.get_pixmap(dpi=144, colorspace=fitz.csGRAY)
            pages.append(digest(f'{pix.width}x{pix.height}:'.encode() + pix.samples))
        row['Seiten'] = pages
    return row


def snapshot(folder, count):
    import fitz
    rows = {}
    for path in inputs(folder, count):
        try:
            rows[path.stem] = inspect(folder, path.stem, fitz)
        except Exception as error:
            raise ValueError(f'{path.stem} in {folder}: {error}') from error
    return dict(schema=1, pymupdf=fitz.VersionBind, werke=rows)


def compare(old, new, strict=False):
    a, b = old['werke'], new['werke']
    if old['schema'] != 1 or a.keys() != b.keys():
        raise ValueError(f'Abweichender Bestand oder Schema {sorted(a.keys() ^ b.keys())}')
    if old['pymupdf'] != new['pymupdf']:
        raise ValueError('PyMuPDF-Version weicht ab. Beide Ordner direkt vergleichen.')
    changed = {}
    for name in sorted(a):
        left, right = a[name], b[name]
        diff = [ext for ext in TYPES if left[ext] != right[ext]]
        if left['Hinweise'] != right['Hinweise']:
            diff.append(f"Hinweise {left['Hinweise']}→{right['Hinweise']}")
        x, y = left['Seiten'], right['Seiten']
        pages = [i+1 for i in range(max(len(x), len(y)))
                 if i >= min(len(x), len(y)) or x[i] != y[i]]
        if diff or pages:
            changed[name] = dict(delta=diff, seiten=pages)
    failed = any(strict or any(k in row['delta'] for k in TYPES[:3])
                 for row in changed.values())
    return changed, int(failed)


def main(args):
    new = snapshot(args.lauf, args.anzahl)
    if args.referenz:
        with args.referenz.open('x', encoding='utf-8') as file:
            json.dump(new, file, ensure_ascii=False, indent=2)
        print(f"Referenz für {len(new['werke'])} Stücke gespeichert")
        return 0
    base = args.basis
    old = snapshot(base, args.anzahl) if base.is_dir() else json.loads(base.read_text('utf-8'))
    change, status = compare(old, new, args.strikt)
    totals = [sum(len(r['Seiten']) for r in data['werke'].values()) for data in (old, new)]
    print(f"{args.anzahl} Stücke | Seiten {totals[0]} → {totals[1]} | Abweichungen {len(change)}")
    for name, row in change.items():
        print(name, *row['delta'], 'Sichtprüfung', row['seiten'] or '–')
    return status


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('lauf', type=Path)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--basis', type=Path)
    group.add_argument('--referenz', type=Path)
    parser.add_argument('--anzahl', type=int, default=16)
    parser.add_argument('--strikt', action='store_true')
    try:
        sys.exit(main(parser.parse_args()))
    except (OSError, ImportError, ValueError, TypeError, KeyError, ET.ParseError) as error:
        print(f'Prüfung abgebrochen: {error}', file=sys.stderr)
        sys.exit(2)
