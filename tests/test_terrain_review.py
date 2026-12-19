"""Regression checks for the S03 p70 evidence packet. No rule execution."""
from copy import deepcopy
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from campaign import terrain_review as terrain


class TerrainReviewTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.chart = terrain.build()
        cls.review, _ = terrain.load(terrain.BASE / 'resolutions.json')
        cls.readers = {k: terrain.load(terrain.BASE / 'readers' / f'{k}.json')[0] for k in 'ab'}

    def test_rebuild_and_strict_status(self):
        expected = json.dumps(self.chart, ensure_ascii=False, indent=2) + '\n'
        self.assertEqual((terrain.BASE / 'chart.json').read_bytes(), expected.encode())
        result = subprocess.run([sys.executable, '-m', 'campaign.terrain_review', '--check', '--strict'],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn('Open scan findings', result.stderr)
        self.assertEqual(json.loads(result.stdout), self.chart['coverage'])

    def test_denominator_and_layout(self):
        chart = self.chart
        self.assertEqual(chart['coverage']['slots'], 224)
        self.assertEqual(chart['coverage']['note_marks'], 22)
        self.assertEqual(chart['row_groups'], {'r23': ['r24', 'r25', 'r26']})
        self.assertEqual(list(chart['headers']), list(terrain.COLUMNS))
        self.assertEqual([g['columns'] for g in chart['groups']],
                         [['nonmotorized', 'motorized'], ['barrage', 'anti_armor', 'close_assault']])
        self.assertEqual(chart['headers']['nonmotorized']['unit'], 'Capability Point')
        self.assertEqual(chart['coverage']['kinds'],
                         dict(print=138, dash=55, unresolved=9, continuation=11, blank=10, zero=1))
        rows = chart['rows']
        self.assertEqual(rows['r27']['breakdown'], dict(kind='zero', literal='0'))
        self.assertEqual(rows['r24']['breakdown'], dict(kind='blank', literal=''))
        self.assertEqual(rows['r14']['breakdown'], dict(kind='dash', literal='-[8]', note='8'))
        self.assertEqual(rows['r09']['close_assault']['from'], 'r09.barrage')
        self.assertEqual(rows['r10']['breakdown']['from'], 'r10.nonmotorized')
        self.assertEqual(rows['r24']['motorized']['from'], 'r24.nonmotorized')
        self.assertEqual(rows['r28']['motorized']['literal'], '+CPA')

    def test_exact_attachments_and_reverse_queries(self):
        expected = {
            '1': ['header.stacking'], '2': ['r03.label'], '3': ['r08.motorized'],
            '4': ['r10.label'], '5': ['r12.label'],
            '6': ['r13.nonmotorized', 'r13.motorized', 'r13.breakdown'],
            '7': ['r13.stacking', 'r14.stacking'],
            '8': ['r14.nonmotorized', 'r14.motorized', 'r14.breakdown'],
            '9': ['r19.motorized'], '10': ['r20.nonmotorized', 'r20.motorized'],
            '11': ['r21.motorized'], '12': ['r24.barrage', 'r25.barrage', 'r26.barrage'],
            '13': ['r27.label', 'r28.label'],
        }
        self.assertEqual({n: info['attached_to'] for n, info in self.chart['notes'].items()}, expected)
        for n, keys in expected.items():
            self.assertEqual(set(terrain.query(self.chart, note=n)['slots']), set(keys))
        self.assertEqual(self.chart['headers']['stacking']['literal'], 'Stacking[1] Limit')
        self.assertEqual(self.chart['notes']['1']['text'].count('anit-aircraft'), 2)
        result = terrain.query(self.chart, 'Major River', 'motorized')
        self.assertEqual(result['slots']['r21.motorized']['cell']['literal'], 'P[11]')
        self.assertEqual(set(result['notes']), {'11'})
        self.assertEqual(len(terrain.query(self.chart, column='motorized')['slots']), 28)
        with self.assertRaisesRegex(ValueError, 'unknown row'):
            terrain.query(self.chart, 'missing')

    def test_unresolved_slots_and_competing_readings(self):
        result = terrain.query(self.chart, 'Road', 'breakdown')
        self.assertEqual(result['findings']['road-fraction']['fields']['r13.breakdown'],
                         dict(a='1/2[6]', b='1/4[6]', scan='1/2[6]'))
        for rid in ('r11', 'r12'):
            for col in terrain.COLUMNS[4:]:
                item = self.chart['rows'][rid][col]
                self.assertEqual(item, dict(kind='unresolved', literal=None, finding='trailing-columns'))
        self.assertIsNone(self.chart['rows']['r04']['breakdown']['literal'])
        self.assertEqual(self.chart['findings']['heavy-dot']['fields']['r04.breakdown']['scan'], '3.')
        self.assertIn('b.1', self.chart['findings']['enemy-letters']['uncertainty'])
        self.assertIn('b.2', self.chart['findings']['trailing-columns']['uncertainty'])

    def test_corrections_never_patch_print(self):
        lead = terrain.query(self.chart, note='4')['later_lead']
        self.assertFalse(lead['adopted'])
        self.assertEqual(lead['scan']['column'], 2)
        self.assertEqual(lead['retyping']['entry']['column'], 3)
        self.assertEqual(lead['retyping']['entry']['id'], 'sep1979-021')
        self.assertEqual(lead['rule_pages']['rule-8-46'], 15)
        self.assertEqual(self.chart['rows']['r10']['label']['literal'], 'Swamp[4]')
        self.assertEqual(self.chart['rows']['r09']['label']['literal'], 'Major City')
        self.assertEqual(self.chart['rows']['r14']['motorized']['literal'], '1[8]')
        self.assertEqual(terrain.query(self.chart, 'Track', 'motorized')['later_lead'], lead)
        self.assertIsNone(terrain.query(self.chart, note='11')['later_lead'])

    def test_unexamined_changes_fail_closed(self):
        for change, message in [
            (lambda r: r['rows'].pop(), 'incomplete packet'),
            (lambda r: r['rows'][0]['cells'].pop(), 'incomplete row'),
            (lambda r: r['rows'][0].update(label='Gravel'), 'label mismatch'),
            (lambda r: r['rows'][0]['cells'].__setitem__(3, '?'), 'unknown or invalid'),
            (lambda r: r['notes'].pop('11'), 'incomplete packet'),
            (lambda r: r['notes'].update({'8': 'Changed note.'}), 'unexamined differences'),
            (lambda r: r['uncertainties'].append('new'), 'unexamined uncertainties'),
            (lambda r: r.update(page=71), 'wrong source'),
        ]:
            readers = deepcopy(self.readers)
            change(readers['a'])
            with self.subTest(message=message), self.assertRaisesRegex(ValueError, message):
                terrain.comparison(self.review, readers)
        review = deepcopy(self.review)
        review['scan']['rows'][12][3] = '1/4[6]'
        with self.assertRaisesRegex(ValueError, 'changed scan'):
            terrain.comparison(review, self.readers)
        review = deepcopy(self.review)
        del review['findings']['road-fraction']
        with self.assertRaisesRegex(ValueError, 'r13.breakdown'):
            terrain.comparison(review, self.readers)

    def test_frozen_originals_and_duplicate_keys(self):
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp) / 'packet'
            shutil.copytree(terrain.BASE, dest)
            path = dest / 'readers/a.json'
            path.write_bytes(path.read_bytes().replace(b'P[11]', b'P'))
            with self.assertRaisesRegex(ValueError, 'changed reading a'):
                terrain.build(dest)
            path.write_text('{"1":"a","1":"b"}')
            with self.assertRaisesRegex(ValueError, 'duplicate JSON key'):
                terrain.load(path)
