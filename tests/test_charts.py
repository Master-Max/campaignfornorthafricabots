import json
from pathlib import Path
import unittest

from campaign.charts import catalog, CLOCKWISE, PANELS, ROOT


class ChartTests(unittest.TestCase):
    def test_catalog(self):
        rows = json.loads((ROOT / 'index.json').read_text())
        self.assertEqual(rows, list(catalog()))
        self.assertEqual([r['page'] for r in rows], list(range(91,180)))
        self.assertEqual(rows[145-91]['related_pages'], [144, 146])
        for row in rows:
            for other in row['related_pages']:
                self.assertIn(row['page'], rows[other-91]['related_pages'])
            page = row['page']
            self.assertGreater(row['words'], 40)
            self.assertTrue(row['source'].endswith(f'#page={page}'))
            self.assertEqual(row['panels'], len(PANELS.get(page, [None])))
            self.assertFalse(row['verified_cells'])
        self.assertEqual(sum(len(r['items']) for r in rows if 96 <= r['page'] <= 110), 50)

    def test_rotated_headers_and_boundaries(self):
        keywords = {99:'CLOSE ASSAULT', 102:'BREAKDOWN', 104:'CONSTRUCTION',
                    107:'BOMBARDMENT', 108:'TRUCK LOSS', 136:'ITALIAN UNIT'}
        self.assertEqual(keywords.keys(), CLOCKWISE.keys())
        for page, term in keywords.items():
            raw = Path(f'data/charts/text/{page:03}.txt').read_text()
            self.assertIn(term, ' '.join(raw.split()).upper(), page)
        sections = (ROOT / 'text/102.txt').read_text().split('\f')
        for block, heading in zip(sections, ['CONVERSION', 'BREAKDOWN', 'REPAIR'], strict=True):
            self.assertIn(heading, block)
