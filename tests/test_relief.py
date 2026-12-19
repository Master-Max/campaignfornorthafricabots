import json
import unittest
from pathlib import Path

from campaign.relief import classify

ROOT = Path(__file__).resolve().parents[1]


class ReliefEvidenceTests(unittest.TestCase):
    def test_observations_are_real_neighbor_pairs(self):
        atlas = json.loads((ROOT/'data/map/atlas.json').read_text())
        cells = {row['id']: row for row in atlas['hexes']}
        seen = set()
        for line in (ROOT/'data/features/relief.jsonl').read_text().splitlines():
            row = json.loads(line)
            self.assertIn(row['to'], cells[row['hex']]['neighbors'].values())
            key = (min(row['hex'], row['to']), max(row['hex'], row['to']), row['kind'])
            self.assertNotIn(key, seen)
            seen.add(key)
            self.assertEqual(row['status'], 'observed')
            self.assertIn(row['page'], range(188, 193))

    def test_color_leads_are_not_classification(self):
        self.assertEqual(classify([(60, 120, 70)]*312), ['green'])
        self.assertEqual(classify([(80, 130, 180)]*312), ['blue'])
        self.assertEqual(classify([(240, 230, 180)]*312), [])
        self.assertEqual(classify([(60, 120, 70)]*20), [])


if __name__ == '__main__':
    unittest.main()
