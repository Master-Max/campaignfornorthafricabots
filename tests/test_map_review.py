import json
from collections import Counter
from pathlib import Path
import tempfile
import unittest
from xml.etree import ElementTree

from campaign.map_review import Index, LEGEND, ROOT, comparison, status


class MapReviewTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.index = Index()

    def test_projection(self):
        index = self.index
        svg = index.svg()
        self.assertEqual(svg, (ROOT/'assets/map/reconstructed.svg').read_text())
        tree = ElementTree.fromstring(svg)
        self.assertEqual(Counter(n.get('id') for n in tree.findall('{*}use')),
                         Counter(index.cells.keys()))
        self.assertEqual(len(index.cells), 7079)
        drawn = Counter((n.get('data-kind'), n.get('data-status'))
                        for n in tree.iter() if n.get('data-kind'))
        self.assertEqual(drawn, Counter((k,status(items)) for (_,_,k),items in index.marks.items()))
        self.assertNotIn('relief-leads', svg)
        self.assertNotIn('luna-nile', svg)
        self.assertNotIn('<image', svg)

    def test_accounting(self):
        report = self.index.report()
        self.assertEqual(report, json.loads((ROOT/'data/features/coverage.json').read_text()))
        self.assertFalse(report['missing_inputs'])
        self.assertEqual(len(LEGEND), 32)
        self.assertEqual(report['represented']+len(report['missing_categories']), len(LEGEND))
        refs = [i['ref'] for items in self.index.marks.values() for i in items]
        refs.extend(i['ref'] for i in self.index.excluded)
        expected = [f'{path}:{n+1}' for path in report['input_records']
                    for n,_ in enumerate((ROOT/path).read_text().splitlines())]
        self.assertCountEqual(refs,expected)
        self.assertEqual(comparison(self.index,report),(ROOT/'visualization/map-review.html').read_text())

    def test_crop_and_alias(self):
        i = self.index
        key = i.resolve('a1934')
        self.assertEqual(key,'B1901')
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)
            i.export(key,1,path,'A2033')
            data = json.loads((path/'records.json').read_text())
            self.assertEqual(data['side'],'A2033')
            self.assertNotEqual((path/'labeled.png').read_bytes(),(path/'source.png').read_bytes())
            self.assertIn(key, (path/'reconstructed.svg').read_text())
            with self.assertRaises(ValueError):
                i.export(key,1,path,'C4807')
            with self.assertRaises(ValueError):
                i.export(key,13,path)
