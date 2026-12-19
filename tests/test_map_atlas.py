import json
from pathlib import Path
import unittest
from xml.etree import ElementTree

from campaign.map import HexMap, render_svg, validate_map


class AtlasTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = json.loads(Path('data/map/atlas.json').read_text())
        cls.board = HexMap(cls.data)

    def test_physical_footprint(self):
        self.assertEqual(len(self.board.tiles), 7079)
        self.assertEqual(len(self.board.aliases), 7170)
        self.assertEqual(sum(t.get('synthetic_id', False) for t in self.board.tiles.values()), 68)
        self.assertNotIn('A4501', self.board.tiles)  # Unnumbered open sea
        self.assertNotIn('C5101', self.board.tiles)
        self.assertIn('C5104', self.board.tiles)
        self.assertEqual(self.board.tiles['A0101']['terrain'], 'rock_gravel')
        self.assertEqual(self.board.tiles['E3613']['name'], 'Alexandria')
        self.assertEqual(self.board.tiles['M0305']['name'], 'Luqa')

    def test_grid_and_sources(self):
        panels = json.loads(Path('assets/tiles/index.json').read_text())['panels']
        size = {p['panel']: (p['width'], p['height']) for p in panels}
        for key, tile in self.board.tiles.items():
            self.assertEqual(tile['neighbors'], self.board.neighbors(key))
            for other in tile['neighbors'].values():
                self.assertIn(key, self.board.tiles[other]['neighbors'].values())
                self.assertEqual(key.startswith('M'), other.startswith('M'))
            for scan in tile['scans']:
                w, h = size[scan['panel']]
                self.assertTrue(0 < scan['x'] < w and 0 < scan['y'] < h)
                self.assertEqual(self.board.resolve(scan['id']), key)
                self.assertIn(f"p{188 + 'ABCDE'.index(scan['panel'])}:{scan['id']}", tile['sources'])

    def test_seam_transitions(self):
        for west, east in zip('ABCD', 'BCDE'):
            self.assertEqual(self.board.resolve(west+'0134'), east+'0101')
            self.assertEqual(self.board.neighbor(west+'0134', 'E'), east+'0102')
            self.assertEqual(self.board.neighbor(west+'0233', 'E'), east+'0201')
            self.assertEqual(self.board.neighbor(east+'0101', 'NW'), west+'0233')
            self.assertEqual(self.board.neighbor(west+'0233', 'SE'), east+'0101')
            self.assertEqual(self.board.tiles[east+'0201']['q'] - self.board.tiles[west+'0201']['q'], 33)

    def test_svg_coverage(self):
        svg = ElementTree.parse('assets/map/atlas.svg')
        keys = [e.get('data-hex-id') for e in svg.iter() if e.get('data-hex-id')]
        self.assertCountEqual(keys, self.board.tiles.keys())

    def test_placement_and_conflicting_edges(self):
        svg = render_svg(self.board, [{'hex_id': 'A0134', 'symbol_id': 'tank'}], '<symbol id="tank"/>', labels=False)
        self.assertIn('href="#tank" data-hex-id="B0101"', svg)
        self.assertTrue(validate_map({'hexes': [
            dict(id='x', q=0, r=0, edges={'E': ['road']}),
            dict(id='y', q=1, r=0, edges={'W': []}),
        ]}))
