import json
import unittest
from collections import Counter

import numpy as np

from campaign.waterways import ROOT, classify


class WaterwayTests(unittest.TestCase):
    def test_profiles(self):
        strip = np.full((45, 81, 3), [252, 235, 184], dtype=np.uint8)
        strip[:, 36:45] = [138, 160, 102]
        self.assertEqual(classify('A', strip)[0], 'wadi')
        self.assertIsNone(classify('E', strip))
        strip[:, 33:48] = [140, 185, 215]
        self.assertEqual(classify('E', strip)[0], 'minor_river')
        strip[:, 30:33] = strip[:, 48:51] = [65, 134, 188]
        self.assertEqual(classify('E', strip)[0], 'major_river')
        strip[:23] = [252, 235, 184]
        self.assertIsNone(classify('E', strip))

    def test_reject_sea_coast_and_rail(self):
        strip = np.full((45, 81, 3), [140, 185, 215], dtype=np.uint8)
        self.assertIsNone(classify('E', strip))
        strip[:, :40] = [252, 235, 184]
        self.assertIsNone(classify('E', strip))
        strip[:] = [252, 235, 184]
        strip[:, 39:42] = strip[::8, 32:49] = [65, 134, 188]
        self.assertIsNone(classify('E', strip))

    def test_records(self):
        cells = {h['id']: h for h in json.loads((ROOT/'data/map/atlas.json').read_text())['hexes']}
        path = ROOT/'data/features/observations/waterways.jsonl'
        rows = list(map(json.loads, path.read_text().splitlines()))
        self.assertEqual(Counter(row['kind'] for row in rows),
                         {'wadi': 702, 'major_river': 103, 'minor_river': 233})
        readings = {}
        for row in rows:
            a, b = row['hex'], row['to']
            self.assertLess(a, b)
            self.assertNotIn((a, b), readings)
            self.assertIn(b, cells[a]['neighbors'].values())
            self.assertEqual(row['status'], 'candidate')
            panel = 'ABCDE'[row['page']-188]
            self.assertEqual(row['scan_id'], '/'.join(
                next(s['id'] for s in cells[cell]['scans'] if s['panel'] == panel)
                for cell in (a, b)))
            readings[a, b] = row['kind']
        self.assertEqual(readings['E1829', 'E1830'], 'major_river')
        self.assertEqual(readings['E3825', 'E3826'], 'minor_river')
        self.assertEqual(readings['A0205', 'A0306'], 'wadi')
        for pair in [('A0106', 'A0107'), ('A0106', 'A0206'), ('A0205', 'A0206'),
                     ('B5602', 'B5603'), ('E3514', 'E3613'), ('E4019', 'E4120')]:
            self.assertNotIn(pair, readings)
