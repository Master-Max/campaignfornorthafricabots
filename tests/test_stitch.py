import json
import unittest
from unittest.mock import patch
from xml.etree import ElementTree as ET

from PIL import Image

from campaign.stitch import registration, FOCUS
from campaign.stitch_crop import crop, ROOT


class StitchTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.index = json.loads((ROOT/'data/map/stitch.json').read_text())
        cls.tiles = json.loads((ROOT/'data/map/atlas.json').read_text())['hexes']

    def test_registration(self):
        self.assertEqual([len(j['controls']) for j in self.index['joins']], [28, 25, 21, 17])
        for join in self.index['joins']:
            fit = registration(self.tiles, join['id'])
            for field, value in fit.items():
                self.assertEqual(join[field], value)
            self.assertLess(join['loo_rms_px'], 3)
            self.assertLess(join['loo_max_px'], 9)
            self.assertEqual(join['preview']['focus'], FOCUS[join['id']])
            with Image.open(ROOT/f"assets/mosaic/{join['id']}.webp") as im:
                self.assertEqual(im.size, (1100, 700))

    def test_native_coverage(self):
        index = self.index
        svg = ET.parse(ROOT/'assets/mosaic/campaign.svg')
        groups = svg.findall('./{*}svg')
        self.assertEqual(len(groups), len(index['tiles']))
        columns = {}
        for g, entry in zip(groups, index['tiles']):
            x, y, w, h = entry['rect']
            path = ROOT / entry['file']
            self.assertEqual((ROOT/'assets/mosaic'/g.find('{*}image').get('href')).resolve(), path)
            self.assertEqual([int(g.get(k)) for k in ('x', 'y', 'width', 'height')], [x, y, w, h])
            with Image.open(path) as im:
                self.assertLessEqual(w, im.width)
                self.assertEqual(h, im.height)
            columns.setdefault((x, w), []).append((y, y+h))
        last = 0
        for (x, w), intervals in sorted(columns.items()):
            self.assertEqual(x, last)
            last = x+w
            intervals.sort()
            self.assertLessEqual(intervals[0][0], 40)
            self.assertGreaterEqual(intervals[-1][1], 10580)
            for left, right in zip(intervals, intervals[1:]):
                self.assertEqual(left[1], right[0])
        self.assertEqual(last, index['width'])
        self.assertEqual(set(index['centers']), {t['id'] for t in self.tiles})
        for x, y in index['centers'].values():
            self.assertTrue(94 <= x < index['width']-94)
            self.assertTrue(150 <= y < 10472)

    def test_targeted_read(self):
        with patch('campaign.stitch_crop.Image.open', wraps=Image.open) as opened:
            result = crop('A0134')
            self.assertLessEqual(opened.call_count, 6)
        self.assertEqual(result.tobytes(), crop('B0101').tobytes())
        self.assertEqual(result.size, (598, 566))
        self.assertEqual(crop('M0106', 0).size, (220, 240))
        with self.assertRaises(ValueError):
            crop('Q9999')
        with self.assertRaises(ValueError):
            crop('B0101', -1)
