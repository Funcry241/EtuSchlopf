"""Lokale Lesehilfe für Quell-ZIP und Assistentenexport, nur Standardbibliothek."""
import argparse
import bisect
import hashlib
import json
import re
import zipfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(z, name):
    if z.namelist().count(name) != 1:
        raise ValueError(f"{name} fehlt oder ist mehrdeutig. Ggf. full.zip wählen.")
    return z.read(name)


# Skip nested comments, strings (including raw strings), and character literals.
TOKEN = re.compile(r'''//[^\n]*|/\*|(?:br|cr|r)(?P<hash>\#*)"|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\\n])'|\bfn\s+(?:r\#)?(?P<name>\w+)\s*(?=[<(])|[{};]''', re.S)
COMMENT = re.compile(r'/\*|\*/')


def functions(text):
    starts = [0] + [m.end() for m in re.finditer('\n', text)]
    stack, rows = [], []
    pos, pending = 0, None
    while (m := TOKEN.search(text, pos)):
        pos = m.end()
        if m[0] == '/*':
            depth = 1
            while depth and (part := COMMENT.search(text, pos)):
                depth += 1 if part[0] == '/*' else -1
                pos = part.end()
            if depth:
                break
        elif m['hash'] is not None:
            marker = '"' + m['hash']
            end = text.find(marker, pos)
            if end < 0:
                break
            pos = end + len(marker)
        elif m['name']:
            pending = (m['name'], bisect.bisect_right(starts, m.start()))
        elif m[0] == '{':
            stack.append(pending)
            pending = None
        elif m[0] == ';':
            pending = None
        elif m[0] == '}' and stack:
            item = stack.pop()
            if item:
                rows.append([*item, bisect.bisect_right(starts, m.start())])
    return sorted(rows, key=lambda row: row[1])


def index(z):
    entries = {}
    for entry in z.infolist():
        name = entry.filename
        if not name.endswith('.rs'):
            continue
        if name in entries:
            raise ValueError(f'Mehrdeutige Quelldatei im ZIP: {name}')
        entries[name] = entry
    if not entries:
        raise ValueError('Keine Rust-Dateien. Bitte das Quell-ZIP wählen.')
    for name in sorted(entries):
        data = z.read(entries[name])
        text = data.decode('utf-8-sig')
        doc = next((s[3:].strip() for s in text.splitlines()[:24]
                    if s.startswith('//!') and s[3:].strip()), '')
        yield [name, sha(data), doc[:130] or name[:-3].replace('/', '::'), functions(text)]


def excerpt(data, start, count):
    if start < 1 or not 1 <= count <= 80:
        raise ValueError('Zeile ab 1, Länge 1 bis 80')
    lines = data.decode('utf-8-sig').splitlines()
    if start > len(lines):
        raise ValueError('Zeile außerhalb der Datei')
    return [[i+1, lines[i][:480]] for i in range(start-1, min(len(lines), start-1+count))]


def source(z, rows, path, symbol, offset, count):
    hits = [r for r in rows if r[0] == path]
    if len(hits) != 1:
        raise ValueError(f'Datei im Index fehlt oder ist mehrdeutig: {path}')
    file = hits[0]
    data = read(z, path)
    if sha(data) != file[1]:
        raise ValueError('Index veraltet')
    matches = [r for r in file[3] if r[0] == symbol]
    if len(matches) != 1:
        raise ValueError(f'Funktion fehlt oder ist mehrdeutig. Treffer {matches}')
    _, start, end = matches[0]
    if not 0 <= offset <= end-start:
        raise ValueError('Offset außerhalb der Funktion')
    return [path, start, end, excerpt(data, start+offset, min(count, end-start-offset+1))]


def fields(data):
    result = {}
    for line in data.decode('utf-8-sig').splitlines():
        if not line.strip():
            continue
        key, sep, value = line.partition('=')
        if not sep or not key or key in result:
            raise ValueError('Fehlendes oder doppeltes Feld im Beleg')
        result[key] = value
    return result


def acceptance(z, source):
    """Check internal consistency only. The launcher owns the verdict."""
    names = [n for n in z.namelist() if n.startswith('accepted-')]
    handover = 'take_lifecycle_handover.txt'
    if handover not in z.namelist():
        if names:
            raise ValueError('Annahmedatei ohne Übergabe')
        return 'nicht belegt'
    h = fields(read(z, handover))
    if h.get('canonical_verdict') != 'accepted':
        if names:
            raise ValueError('Annahmedatei widerspricht Übergabe')
        return 'nicht belegt'
    rev, digest = h['take_revision'], h['candidate_sha256']
    expected = f'accepted-r{rev}-{digest}.txt'
    if not (h.get('schema') == '1' and re.fullmatch('[0-9]+', rev)
            and source == 'r' + rev and re.fullmatch('[0-9a-f]{64}', digest)
            and names == [expected]):
        raise ValueError('Revision oder Annahmedatei passt nicht zur Übergabe')
    raw = read(z, expected)
    if str(len(raw)) != h['acceptance_bytes'] or sha(raw) != h['acceptance_sha256']:
        raise ValueError('Länge oder Prüfsumme des Annahmebelegs stimmt nicht')
    a = fields(raw)
    if (a.get('schema') != '2' or a['accepted_zip_sha256'] != digest
            or a['take_revision'] != rev
            or any(not h[k] or h[k] != a[k] for k in ('from_version', 'to_version'))):
        raise ValueError('Annahmebeleg und Übergabe widersprechen sich')
    return 'Belegpaar stimmig'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('zip')
    sub = parser.add_subparsers(dest='mode', required=True)
    sub.add_parser('index')
    sub.add_parser('status')
    sub.add_parser('delta')
    sub.add_parser('stuecke')
    p = sub.add_parser('beleg')
    p.add_argument('project')
    p = sub.add_parser('quelle')
    p.add_argument('indexfile', type=argparse.FileType('r', encoding='utf8'))
    p.add_argument('path')
    p.add_argument('symbol')
    p.add_argument('--offset', type=int, default=0)
    p = sub.add_parser('zeilen')
    p.add_argument('path')
    p.add_argument('start', type=int)
    parser.add_argument('--count', type=int, default=8)
    a = parser.parse_args()
    with zipfile.ZipFile(a.zip) as z:
        if a.mode == 'index':
            out = list(index(z))
        elif a.mode == 'quelle':
            out = source(z, json.load(a.indexfile), a.path, a.symbol, a.offset, a.count)
        elif a.mode == 'zeilen':
            out = excerpt(read(z, a.path), a.start, a.count)
        elif a.mode == 'stuecke':
            debug = json.loads(read(z, 'assistant_debug.json'))
            out = {k:debug[k] for k in ('project_fields','projects')}
        elif a.mode == 'beleg':
            out = json.loads(read(z, 'assistant_debug.json'))['report_evidence'][a.project]
        else:
            d = json.loads(read(z, 'assistant_delta.json'))
            if d.get('schema') != 2:
                raise ValueError('Diagnose unvollständig, Originalberichte prüfen')
            keys = ('source parent build_clippy_test_exit clippy_warnings passed_failed_ignored scores'
                    if a.mode == 'status' else
                    'source parent baseline_sha256 comparison delta status_changes pdf_meta xml_changed')
            out = {k: d[k] for k in keys.split() if k in d}
            if a.mode == 'status':
                out['acceptance_check'] = acceptance(z, d.get('source'))
                out['acceptance_files'] = [n for n in z.namelist() if n.startswith('accepted-')]
            else:
                debug = json.loads(read(z, 'assistant_debug.json'))
                out.update({k:v for k,v in debug.items() if k.startswith(('pdf_', 'xml_', 'musicxml'))})
        print(json.dumps(out, separators=(',', ':')))


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, IndexError, zipfile.BadZipFile) as error:
        raise SystemExit(f'Kurzdiagnose abgebrochen: {error}') from None
