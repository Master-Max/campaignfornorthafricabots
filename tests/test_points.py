import csv
import json
from pathlib import Path
import unittest

import numpy as np

from campaign.points import DIGEST, OUT, ROOT, readings, records, score


class PointTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.items = [json.loads(line) for line in OUT.read_text().splitlines()]
        cls.by_key = {(r['hex'], r['kind']): r for r in cls.items}
        atlas = json.loads(Path('data/map/atlas.json').read_text())['hexes']
        cls.source = {s['id']: (h['id'], s) for h in atlas for s in h['scans']}

    def test_coverage(self):
        report = json.loads((ROOT/'point-coverage.json').read_text())
        self.assertEqual(report['source_sha256'], DIGEST)
        self.assertEqual(report['scans'], len(self.source))
        self.assertEqual(sum(report['panels'].values()), 7170)
        self.assertEqual(len(self.items), len(self.by_key))
        for item in self.items:
            key, scan = self.source[item['scan_id']]
            self.assertEqual(key, item['hex'])
            self.assertIsNone(item['to'])
            self.assertEqual(item['page'], 188+'ABCDE'.index(scan['panel']))
            self.assertIn(item['status'], ('observed', 'candidate', 'disputed'))
            self.assertTrue(0 <= item.get('score', 0) <= 1)
        for kind, states in report['by_kind'].items():
            for status, count in states.items():
                self.assertEqual(count, sum(r['kind']==kind and r['status']==status for r in self.items))

    def test_source_readings(self):
        for (scan, kind), (status, name) in readings().items():
            row = self.by_key[self.source[scan][0], kind]
            self.assertEqual((row['status'], row.get('name', '')), (status, name))
        self.assertEqual(self.by_key['E3714', 'port']['status'], 'disputed')
        self.assertIn('D3714', self.by_key['D3814', 'port']['note'])
        self.assertIn(('D3714', 'village_bir'), self.by_key)
        self.assertIn(('M0406', 'flying_boat_alighting_area'), self.by_key)
        self.assertIn(('M0406', 'port'), self.by_key)
        self.assertEqual(sum(r['kind']=='oasis' for r in self.items), 8)

    def test_detection_and_duplicate_priority(self):
        patch = np.zeros((100, 100), dtype='float32')
        template = np.eye(11, dtype='float32')
        self.assertEqual(score(patch, template), 0)
        patch[40:51, 40:51] = template
        self.assertGreater(score(patch, template), .99)
        points = records(self.source, {('B5501', 'village_bir'): .87, ('A0101', 'port'): .82})
        by_key = {(r['hex'], r['kind']): r for r in points}
        self.assertEqual(by_key['B5501', 'village_bir']['scan_id'], 'A5534')
        self.assertEqual(by_key['A0101', 'port']['status'], 'candidate')

    def test_unlocated(self):
        boxes = list(csv.DictReader((ROOT/'point-boxes.csv').read_text().splitlines()))
        self.assertEqual(sum(r['kind']=='holding' for r in boxes), 8)
        panels = json.loads(Path('assets/tiles/index.json').read_text())['panels']
        for r in boxes:
            l, t, x, y = map(int, r['crop_north_up_px'].split())
            p = panels[int(r['page'])-188]
            self.assertTrue(0 <= l < x <= p['width'] and 0 <= t < y <= p['height'])
