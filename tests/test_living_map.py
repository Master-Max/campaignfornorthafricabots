import io
import json
import unittest
from contextlib import redirect_stdout, redirect_stderr
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from campaign import living_map as lm


class LivingMapTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.summary, cls.rows = lm.compare()

    def query(self, *args):
        with patch.object(lm, 'compare', return_value=(self.summary, self.rows)):
            with redirect_stdout(io.StringIO()) as output:
                lm.main(args)
        return json.loads(output.getvalue())

    def test_snapshot(self):
        tables = lm.load()
        self.assertEqual(len(tables['hexes']), 7073)
        self.assertEqual(len(tables['hexsides']), 4365)
        self.assertEqual(len(tables['places']), 51)
        self.assertNotIn(b'"notes"', lm.SNAPSHOT.read_bytes())
        with TemporaryDirectory() as root:
            file = Path(root) / 'data/map/hexes.json'
            file.parent.mkdir(parents=True)
            file.write_text('{}')
            with self.assertRaisesRegex(ValueError, 'SHA-256 mismatch'):
                lm.project(Path(root))

    def test_grid(self):
        self.assertEqual(self.summary['shared'], 7010)
        self.assertEqual(self.summary['local_only'], ['B5134'])
        self.assertEqual(self.summary['living_only'], [])
        self.assertEqual(self.summary['aliases'], 91)
        self.assertEqual(self.summary['shared_aliases'], 91)
        self.assertEqual(self.summary['geometry_differences'], 0)
        self.assertEqual(self.summary['local_shared_directed'], 41132)
        self.assertEqual(self.summary['living_shared_directed'], 41132)
        self.assertEqual(self.summary['seams'], 359)
        self.assertEqual(self.summary['one_sided'], 8)
        self.assertEqual(self.summary['unpaired_ends'], 9)
        self.assertEqual(self.summary['counts']['malta'], {'name_only': 6})
        self.assertEqual(self.query('lookup', 'M0504', '--layer', 'fill')['total'], 0)

    def test_aliases_and_incident_marks(self):
        hit = self.query('lookup', 'A1934/A2033', '--kind', 'track')['results'][0]
        self.assertEqual(hit['key'], 'A2033/B1901')
        self.assertEqual(hit['local'][0]['scan_id'], 'A2033/A1934')
        self.assertEqual(hit['living']['east_side'], 'NW')
        self.assertEqual(hit['local'][0]['status'], 'candidate')
        scan = self.query('lookup', 'A5534', '--layer', 'scan')['results'][0]
        self.assertEqual(scan['local'], {'A5534': 'coast', 'B5501': 'heavy_vegetation'})
        self.assertEqual(scan['status'], 'disputed')
        self.assertEqual(self.summary['counts']['fill'],
                         {'same': 6573, 'different': 226, 'incompatible': 211})

    def test_separate_correction_and_direction(self):
        rows = self.query('lookup', 'D2328/D2228')['results']
        self.assertEqual(len(rows), 2)
        correction, comparison = rows
        self.assertEqual(correction['layer'], 'correction')
        self.assertIsNone(correction['up'])
        self.assertEqual(comparison['status'], 'living_only')
        self.assertIsNone(comparison['local'])
        self.assertEqual(comparison['living']['up'], 'D2328')
        self.assertEqual(self.summary['counts']['orientation'],
                         {'same': 851, 'unknown': 24, 'conflict': 1})
        conflict = self.query('differences', '--status', 'conflict')['results'][0]
        self.assertEqual(conflict['key'], 'C0323/C0423')
        self.assertEqual(conflict['ink_faces'], [conflict['up']])

    def test_symbols_and_coverage(self):
        self.assertEqual(self.summary['counts']['village_bir'],
                         {'same': 129, 'local_only': 1, 'living_only': 4})
        self.assertEqual(self.summary['counts']['major_city'], {'same': 11})
        self.assertEqual(self.summary['counts']['border'], {'same': 83, 'living_only': 1})
        self.assertEqual(self.query('differences', '--kind', 'border')['results'][0]['key'],
                         'C4122/C4221')
        marks = self.query('lookup', 'E3714', '--layer', 'context')['results']
        self.assertTrue(any(r['local']['status'] == 'disputed' for r in marks))
        self.assertNotIn('luna-nile', str(self.rows))

    def test_bounds(self):
        result = self.query('differences', '--layer', 'fill', '--status', 'different',
                            '--offset', '225', '--limit', '2')
        self.assertEqual(result['total'], 226)
        self.assertEqual(len(result['results']), 1)
        for args in [('differences', '--limit', '21'), ('differences', '--offset', '-1'),
                     ('lookup', 'A0101/A0101')]:
            with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                self.query(*args)
