import importlib.util
import io
from pathlib import Path
import unittest
import zipfile

spec = importlib.util.spec_from_file_location('kurz', Path(__file__).parents[1] / 'kurz.py')
k = importlib.util.module_from_spec(spec)
spec.loader.exec_module(k)


class Kurz(unittest.TestCase):
    def test_scope_and_offset(self):
        src = b'//! Parser\n/* /* fn ghost() {} */ */ pub fn check<T>() {\n let s = r#"fn wrong() {"#;\n}\n'
        with zipfile.ZipFile(io.BytesIO(), 'w') as z:
            z.writestr('src/mod.rs', src)
            rows = list(k.index(z))
            self.assertEqual(rows[0][2:], ['Parser', [['check', 2, 4]]])
            self.assertEqual(k.source(z, rows, 'src/mod.rs', 'check', 1, 8)[3][-1], [4, '}'])
            rows[0][1] = 'stale'
            with self.assertRaises(ValueError):
                k.source(z, rows, 'src/mod.rs', 'check', 0, 1)

    def test_duplicate_symbol_and_missing_report(self):
        with zipfile.ZipFile(io.BytesIO(), 'w') as z:
            z.writestr('a.rs', b'mod a {fn f(){}} mod b {fn f(){}}')
            with self.assertRaises(ValueError):
                k.source(z, list(k.index(z)), 'a.rs', 'f', 0, 1)
            with self.assertRaises(ValueError):
                k.read(z, 'absent')

    def test_limits(self):
        for start, count in [(0, 1), (2, 1), (1, 81)]:
            with self.assertRaises(ValueError):
                k.excerpt(b'x', start, count)

    def test_source_index_requires_unique_rust_entries(self):
        with zipfile.ZipFile(io.BytesIO(), 'w') as z:
            z.writestr('x.txt', b'')
            with self.assertRaises(ValueError):
                list(k.index(z))
            z.writestr('a.rs', b'fn f(){}')
            rows = list(k.index(z))
            for broken in ([], rows + rows):
                self.assertRaises(ValueError, k.source, z, broken, 'a.rs', 'f', 0, 1)
            with self.assertWarns(UserWarning):
                z.writestr('a.rs', b'fn g(){}')
            with self.assertRaises(ValueError):
                list(k.index(z))

    def test_acceptance_needs_both_consistent_records(self):
        digest = 'a' * 64
        name = f'accepted-r17-{digest}.txt'
        versions = 'from_version=1\nto_version=2\ntake_revision=17\n'
        record = ('schema=2\n' + versions + 'accepted_zip_sha256=' + digest).encode()
        h = ('schema=1\n' + versions + 'canonical_verdict=accepted\n'
             f'candidate_sha256={digest}\nacceptance_bytes={len(record)}\n'
             f'acceptance_sha256={k.sha(record)}')
        with zipfile.ZipFile(io.BytesIO(), 'w') as z:
            self.assertEqual(k.acceptance(z, 'r17'), 'nicht belegt')
            z.writestr(name, record)
            self.assertRaises(ValueError, k.acceptance, z, 'r17')
            z.writestr('take_lifecycle_handover.txt', h)
            self.assertEqual(k.acceptance(z, 'r17'), 'Belegpaar stimmig')
            self.assertRaises(ValueError, k.acceptance, z, 'r18')
        for bad in (h.replace('accepted', 'rejected'), h.replace('version=1', 'version=3'),
                    h.replace(k.sha(record), '0' * 64), h + '\ntake_revision=17'):
            with zipfile.ZipFile(io.BytesIO(), 'w') as z:
                z.writestr(name, record)
                z.writestr('take_lifecycle_handover.txt', bad)
                self.assertRaises(ValueError, k.acceptance, z, 'r17')
