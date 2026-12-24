import copy
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import korpusdiff as kd
import korpuslauf as kl


class Korpus(unittest.TestCase):
    def setUp(self):
        row = dict.fromkeys(kd.TYPES, 'alt')
        row.update(Seiten=['a', 'b'], Hinweise=0)
        self.old = dict(schema=1, pymupdf='1', werke={'Werk': row})
        self.new = copy.deepcopy(self.old)
        self.row = self.new['werke']['Werk']

    def test_equal(self):
        self.assertEqual(kd.compare(self.old, self.new, True), ({}, 0))

    def test_changed_pages(self):
        self.row.update(Seiten=['a', 'c', 'd'])
        self.row['.pdf'] = 'neu'
        changes, code = kd.compare(self.old, self.new)
        self.assertEqual(code, 0)
        self.assertEqual(changes['Werk']['seiten'], [2, 3])
        self.assertEqual(kd.compare(self.new, self.old, True)[1], 1)

    def test_xml_and_midi(self):
        for key in kd.TYPES[:3]:
            new = copy.deepcopy(self.old)
            new['werke']['Werk'][key] = 'neu'
            self.assertEqual(kd.compare(self.old, new)[1], 1)

    def test_version(self):
        self.new['pymupdf'] = '2'
        self.assertRaises(ValueError, kd.compare, self.old, self.new)

    def test_replaced(self):
        self.new['werke'] = {'Anderes': self.row}
        self.assertRaises(ValueError, kd.compare, self.old, self.new)

    def test_stale(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            self.assertRaises(ValueError, kl.inputs, folder, 16)
            (folder / 'Werk.mid').touch()
            self.assertRaises(FileExistsError, kl.run, Path(sys.executable), folder, folder, 1)

    def test_foreign_pdf(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            for ext in kd.TYPES:
                data = b'MThd' if ext == '.mid' else b'<score-partwise><movement-title>Werk</movement-title></score-partwise>'
                (folder / ('Werk' + ext)).write_bytes(data)
            (folder / 'Werk.result.txt').write_text(
                'Project: Werk\nPartitur: Werk\nErgebnis: OK\nBlocker: 0 | Warnungen: 0 | Hinweise: 0\n',
                encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'passen nicht'):
                kd.inspect(folder, 'Werk', None)

    def test_title_and_project_are_independent(self):
        xml = b'<score-partwise><movement-title>A &amp; B</movement-title></score-partwise>'
        files = {ext: xml for ext in kd.TYPES[1:3]}
        text = 'Project: A_B\nPartitur: A_B\nErgebnis: OK'
        kd.check_identity('A_B', files, text)
        for invalid in [text.replace('A_B', 'A & B', 1), text.replace('Partitur: A_B', 'Partitur: A & B'),
                        text.replace('OK', 'Fehler'), text + '\nErgebnis: Fehler',
                        text + '\nPartitur: X']:
            self.assertRaises(ValueError, kd.check_identity, 'A_B', files, invalid)
        for invalid in [xml.replace(b'A &amp; B', b'X'), b'<score-partwise/>',
                        xml.replace(b'</score-partwise>', b'<movement-title>X</movement-title></score-partwise>')]:
            files['.render.musicxml'] = invalid
            self.assertRaises(ValueError, kd.check_identity, 'A_B', files, text)
