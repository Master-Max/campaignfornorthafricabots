import json
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
import unittest

from campaign.september_formations import BASE, validate


class SeptemberFormations(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.base = Path(tmp.name)
        for name in ('a.json', 'b.json', 'assessment.json'):
            shutil.copyfile(BASE / name, self.base / name)
        self.data = validate(self.base)
        self.tables = self.data['formations']

    def reject_change(self):
        (self.base / 'assessment.json').write_text(json.dumps(self.data))
        with self.assertRaisesRegex(ValueError, 'assessment differs'):
            validate(self.base)

    def test_reader_binding(self):
        for reader in ('a', 'b'):
            with self.subTest(reader=reader):
                path = self.base / f'{reader}.json'
                original = path.read_bytes()
                path.write_bytes(original.replace(b'65/17', b'65/71'))
                with self.assertRaisesRegex(ValueError, f'frozen reader {reader}'):
                    validate(self.base)
                path.write_bytes(original)

    def test_coverage(self):
        self.assertEqual({k: len(t['rows']) for k, t in self.tables.items()},
                         {'61': 14, '62': 14, '63': 15})
        del self.tables['61']['rows']['sep1979-61-04']
        self.reject_change()

    def test_numbers(self):
        for key, artillery in [('61', '6 x 75/27 Gun, 3 x 100/17 Howitzer, 6 x Light AA'),
                               ('62', '6 x 75/27 Gun, 3 x 105/28 Gun, 3 x Light AA'),
                               ('63', '6 x 75/18 Gun-Howitzer, 3 x 100/17 Howitzer, 3 x Light AA')]:
            table = self.tables[key]
            self.assertEqual(table['morale'], '-1')
            self.assertEqual({r['arrives'] for r in table['rows'].values()},
                             {'3/10'} if key == '61' else {'D'})
            self.assertEqual(table['rows'][f'sep1979-{key}-12']['toe'], artillery)
        self.tables['63']['rows']['sep1979-63-12']['toe'] = artillery.replace('75/18', '75/27')
        self.reject_change()

    def test_notes_and_blanks(self):
        for key, index, piece in [('62', '14', 's02-r06-c03'), ('63', '15', 's02-r06-c04')]:
            row = self.tables[key]['rows'][f'sep1979-{key}-{index}']
            self.assertEqual((row['note'], row['id_code'], row['toe']), ('a', '', ''))
            self.assertEqual(row['candidate_ids'], [piece])
            self.assertEqual(row['parent'], 'Libyan Tank Command')
            self.assertEqual(row['initial_attachment'], key)
            self.assertEqual(row['local_oa']['toe'], '9 x CV33')
        row['id_code'] = row['local_oa']['id_code']
        self.reject_change()

    def test_ambiguity(self):
        for key, size in [('61', 4), ('62', 4), ('63', 3)]:
            rows = self.tables[key]['rows']
            self.assertEqual([r['id_code'] for r in rows.values() if r['ambiguous_label']],
                             ['bb', 'rr', 'bbb'])
            for row in rows.values():
                if row['ambiguous_label']:
                    self.assertEqual(len(row['candidate_ids']), size)
        row = self.tables['61']['rows']['sep1979-61-10']
        self.assertEqual(row['other_parent_ids'], ['s01-r06-c15'])
        row['candidate_ids'] = row['candidate_ids'][:1]
        self.reject_change()
