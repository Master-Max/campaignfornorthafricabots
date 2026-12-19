import json
import unittest

import numpy as np

from campaign.landforms import BORDER, EXAMPLES, ROOT, classify, edges, strip


class LandformTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.atlas = json.loads((ROOT/'data/map/atlas.json').read_text())
        cls.rows = [json.loads(line) for line in
                    (ROOT/'data/features/observations/landforms.jsonl').read_text().splitlines()]

    def test_calibration(self):
        seen = {}
        for a, b, panel, first, second in edges(self.atlas):
            key = f'{a}-{b}'
            if key in EXAMPLES:
                seen[key] = classify(strip(panel, first, second))[0]
        self.assertEqual(seen, EXAMPLES)
        plain = np.full((105, 109, 3), (175, 146, 32), dtype=np.uint8)
        self.assertEqual(classify(plain), (None, []))

    def test_sources(self):
        sides = {(a, b, 188+'ABCDE'.index(panel), first['id']+'/'+second['id'])
                 for a, b, panel, first, second in edges(self.atlas)}
        seen = set()
        for row in self.rows:
            a, b = row['hex'], row['to']
            self.assertIn((a, b, row['page'], row['scan_id']), sides)
            if row['kind'] != 'border':
                self.assertTrue(set(row['ink_faces']) <= {a, b})
                self.assertIsNone(row['high_side'])
            key = a, b, row['kind']
            self.assertNotIn(key, seen)
            seen.add(key)
            self.assertIn(row['status'], {'candidate', 'observed'})
        self.assertEqual({r['page'] for r in self.rows}, set(range(188, 193)))

    def test_border(self):
        sides = [(r['hex'], r['to']) for r in self.rows if r['kind'] == 'border']
        self.assertEqual(len(sides), 83)
        self.assertEqual({a[1:]+b[1:] for a, b in sides}, BORDER)
        neighbors = {h['id']: set(h['neighbors'].values()) for h in self.atlas['hexes']}
        for left, right in zip(sides, sides[1:]):
            # Consecutive printed sides meet at a vertex of three neighboring cells.
            a, b = set(left) ^ set(right)
            self.assertIn(b, neighbors[a])
