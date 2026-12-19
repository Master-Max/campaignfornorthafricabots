import json
from pathlib import Path
import subprocess
import sys
import unittest

from campaign.counter_records import records, OUT
from campaign.lookup import QUARANTINED, feature_files, feature_rows, lookup


class LookupTests(unittest.TestCase):
    def test_counter_projection(self):
        items = [json.loads(line) for line in OUT.read_text().splitlines()]
        self.assertEqual(items, list(records(json.loads(Path('data/counters/index.json').read_text()))))
        self.assertEqual(len({r['id'] for r in items}), 1800)
        self.assertEqual(sum(r['back'] is not None for r in items), 200)
        for c in items:
            self.assertEqual(set(c['front']), {'page', 'label'})
            self.assertNotIn('atlas', c)
        self.assertEqual(lookup('counter', 's01-r01-c01')['results'][0]['title'], '16 Pist')
        self.assertEqual(lookup('counter', '16 Pist')['results'][0]['page'], 182)
        self.assertEqual([r['page'] for r in lookup('counter', 's09-r01-c11')['results']], [186, 187])

    def test_transcription_labels(self):
        for domain, key, label in [('rule', '8.31', 'extracted transcription'),
                                   ('section', '21', 'extracted transcription'),
                                   ('chart', '8.37', 'extracted manual transcription')]:
            with self.subTest(domain=domain, key=key):
                self.assertEqual(lookup(domain, key)['results'][0]['certainty'], label)

    def test_sources(self):
        self.assertEqual([r['page'] for r in lookup('rule', '12.0')['results']], [19, 45])
        pasta = lookup('rule', '52.6')['results'][0]
        self.assertEqual(pasta['page'], 69)
        self.assertEqual(pasta['evidence_status'], 'disputed')
        self.assertEqual(lookup('chart', '8.37')['results'][0]['kind'], 'chart')
        self.assertIn('74', lookup('rule', '54.14')['results'][0]['continuation'])
        self.assertEqual(lookup('chart', '21.38')['results'][0]['page'], 102)
        self.assertEqual(lookup('page', '102')['results'][0]['rotation_clockwise'], 90)
        self.assertEqual(lookup('log', 'supply-dump')['results'][0]['fields'], 72)
        self.assertEqual(lookup('log', 'supply-dump:dumps.01.hex')['results'][0]['field_type'], 'text')
        for n in range(1, 193):
            page = lookup('page', str(n))['results'][0]
            self.assertEqual(page['page'], n)
            self.assertTrue(Path(page['path']).is_file(), page['path'])

    def test_headless(self):
        for key, expected in [('C4807', 'C4807'), ('Tobruk', 'C4807'), ('A0134', 'B0101')]:
            result = lookup('hex', key)['results'][0]
            self.assertEqual(result['id'], expected)
            self.assertIn('semantic/', result['path'])
        seam = lookup('hex', 'B4534')['results'][0]
        self.assertEqual(seam['id'], 'C4501')
        self.assertEqual(seam['terrain_disagreement'], {'B4534': 'clear', 'C4501': 'rock_gravel'})
        out = subprocess.check_output([sys.executable, '-S', '-m', 'campaign.lookup',
                                       'counter', 's01-r01-c01', '--json'])
        self.assertEqual(json.loads(out)['total'], 1)

    def test_incident_features(self):
        a = lookup('feature', 'a1934/A2033')['results']
        self.assertEqual(a, lookup('feature', 'A2033/B1901')['results'])
        self.assertTrue(any(r['status'] == 'candidate' and r['title'] == 'track' for r in a))
        self.assertEqual(lookup('hex', 'A1934')['results'][0]['feature_records'],
                         lookup('hex', 'B1901')['results'][0]['feature_records'])
        edge = lookup('feature', 'C3921/C3821')['results']
        self.assertTrue({'track', 'unfinished_railroad'} <= {r['title'] for r in edge})
        self.assertTrue(any(r['title'] == 'wadi' for r in lookup('feature', 'A0107')['results']))
        for row in edge:
            path, line = row['path'].split(':')
            source = json.loads(Path(path).read_text().splitlines()[int(line)-1])
            self.assertEqual((source['kind'], source['status']), (row['title'], row['status']))

    def test_feature_inventory_matches_map_review(self):
        coverage = json.loads(Path('data/features/coverage.json').read_text())
        expected = {f'{path}:{n}' for path, count in coverage['input_records'].items()
                    for n in range(1, count + 1)}
        excluded = {r['ref'] for r in coverage['excluded_records']}
        self.assertEqual({r['path'] for r in feature_rows({}, QUARANTINED)}, excluded)
        self.assertEqual({r['path'] for r in feature_rows({}, feature_files())}, expected - excluded)

    def test_feature_review_and_bounds(self):
        out = subprocess.check_output([sys.executable, '-S', '-m', 'campaign.lookup',
                                       'hex', 'E3714', '--json'])
        cell = json.loads(out)['results'][0]
        summary = cell['feature_records']
        self.assertLessEqual(len(summary['sample']), 5)
        self.assertEqual(summary['sample'][0]['status'], 'disputed')
        self.assertGreaterEqual(summary['by_status']['disputed'], 1)
        self.assertTrue(any('luna-nile' in path for path in cell['quarantined']['paths']))
        rows = lookup('feature', 'E3714', limit=20)
        self.assertEqual(rows['total'], summary['total'])
        self.assertNotIn('luna-nile', json.dumps(rows))
        self.assertEqual(rows['results'][1:3], lookup('feature', 'E3714', offset=1, limit=2)['results'])
        self.assertEqual(lookup('feature', 'port')['results'][0]['title'], 'port')
        self.assertEqual(lookup('feature', 'disputed')['results'][0]['status'], 'disputed')

    def test_limits(self):
        a = lookup('section', '12', limit=2)
        b = lookup('section', '12', limit=2, offset=2)
        self.assertGreater(a['total'], 4)
        self.assertEqual(a['results']+b['results'], lookup('section', '12', limit=4)['results'])
        self.assertEqual(lookup('rule', '999.999')['total'], 0)
        for domain, query, limit in [('log', 'pow', 21), ('page', '193', 5), ('chart', '', 1)]:
            with self.assertRaises(ValueError):
                lookup(domain, query, limit=limit)
