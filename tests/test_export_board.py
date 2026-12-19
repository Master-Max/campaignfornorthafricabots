"""Headless board projection, including failures invisible to axial lookup."""

import json
import unittest

from campaign.export_board import FIXTURE, ROOT, project, render
from campaign.hex_records import records


class ExportBoardTests(unittest.TestCase):
    def test_checked_in_projection(self):
        self.assertEqual(render().encode(), FIXTURE.read_bytes())

    def setUp(self):
        self.atlas = {"hexes": [
            dict(id="A1933", q=41, r=-18, scans=[dict(panel="A", id="A1933", terrain="clear")],
                 sources=["p188:A1933"], terrain="clear", terrain_method="inferred",
                 neighbors={"E": "B1901"}),
            dict(id="B1901", q=42, r=-18,
                 scans=[dict(panel="A", id="A1934", terrain="clear"),
                        dict(panel="B", id="B1901", terrain="clear")],
                 sources=["p188:A1934", "p189:B1901"], terrain="clear",
                 terrain_method="inferred", neighbors={"W": "A1933"}),
        ]}
        self.semantic = list(records(self.atlas))
        self.pair = dict(west=dict(atlas_id="A1934", status="visible", atlas_conflicts={}),
                         east=dict(atlas_id="B1901", status="visible", atlas_conflicts={}),
                         support="both_complete")
        self.joins = {"AB": {"crossings": ["A1933 E B1901"]}}

    def rows(self):
        return list(project(self.atlas, self.semantic, [self.pair], self.joins))

    def test_rejects_stale_semantic_records(self):
        self.semantic[0]["id"] = "A1934"
        with self.assertRaisesRegex(ValueError, "semantic record"):
            self.rows()

    def test_rejects_missing_reciprocal_even_if_both_inputs_agree(self):
        self.atlas["hexes"][1]["neighbors"].clear()
        with self.assertRaisesRegex(ValueError, "axial neighbors"):
            self.rows()

    def test_rejects_alias_collision(self):
        self.atlas["hexes"][1]["scans"][0]["id"] = "A1933"
        with self.assertRaisesRegex(ValueError, "conflicting scan alias"):
            self.rows()

    def test_rejects_conflicting_label_or_crossing(self):
        self.assertEqual(self.rows()[1], "B1901\t42\t-18\tother\tA1934\tboth_complete\n")
        self.pair["west"]["status"] = "partial"
        with self.assertRaisesRegex(ValueError, "conflicting seam review"):
            self.rows()
        self.pair["support"] = "one_complete"
        self.assertTrue(self.rows()[1].endswith("\tone_complete\n"))
        self.joins["AB"]["crossings"].clear()
        with self.assertRaisesRegex(ValueError, "audited crossings"):
            self.rows()


if __name__ == "__main__":
    unittest.main()
