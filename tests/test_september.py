import json
from collections import Counter
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


class SeptemberIndexTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.index = json.loads((ROOT / 'data/external/september-1979.json').read_text())
        cls.entries = cls.index['entries']
        cls.rules = json.loads((ROOT / 'data/rules/index.json').read_text())

    def test_identity_and_source(self):
        source = next(x for x in json.loads((ROOT / 'data/external/sources.json').read_text())['sources'] if x['id'] == 'spi-sep1979')
        self.assertEqual(self.index['source_id'], source['id'])
        self.assertEqual(self.index['sha256'], source['sha256'])
        self.assertIn('unverified', self.index['status'])
        self.assertEqual(len(self.entries), 119)
        self.assertEqual(len({e['id'] for e in self.entries}), len(self.entries))
        self.assertEqual([e['id'] for e in self.entries], [f'sep1979-{i:03d}' for i in range(1, 120)])

    def test_coverage_by_column(self):
        counts = Counter((e['page'], e['column']) for e in self.entries)
        self.assertEqual(counts, {(1, 1): 7, (1, 2): 13, (1, 3): 14,
                                  (2, 1): 12, (2, 2): 16, (2, 3): 11,
                                  (3, 1): 18, (3, 2): 12, (3, 3): 13,
                                  (4, 1): 1, (4, 2): 1, (4, 3): 1})
        self.assertEqual(Counter(e['target'] for e in self.entries)['4.44b'], 6)
        self.assertTrue({'map', 'chart', 'table', 'counter', 'rule', 'scenario', 'example', 'note'} <= {e['kind'] for e in self.entries})

    def test_reviewed_timing_and_port_conditions(self):
        entries = {e['id']: e for e in self.entries}
        self.assertIn('gone by February 1941', entries['sep1979-009']['description'])
        port = entries['sep1979-067']['description']
        for condition in ('outbound points have no effect', '50%', 'one third', 'one SP maximum', 'turn, not a stage'):
            self.assertIn(condition, port)

    def test_anchors_and_comparison_leads(self):
        valid = {r['anchor'] for r in self.rules}
        for entry in self.entries:
            self.assertIsInstance(entry['target'], str)
            self.assertTrue(entry['description'])
            self.assertTrue(set(entry['local_anchors']) <= valid, entry['id'])
        by_target = {e['target']: e for e in self.entries}
        self.assertTrue({'rule-8-37', 'chart-8-37', 'rule-8-46'} <= set(by_target['8.37']['local_anchors']))
        self.assertIn('rule-20-72', by_target['20.72']['local_anchors'])
        self.assertIn('2228/2328', by_target['Map "D": Hexside 2228/2328']['target'])
        self.assertIn('conflicting', by_target['29.61']['description'])


if __name__ == '__main__':
    unittest.main()
