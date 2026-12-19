"""Boundary geometry regressions, including graph edits invisible to axial lookup."""

import json
import unittest
from copy import deepcopy

from campaign.map import HexMap
from campaign.seam_topology import MAP, REPORT, audit, audit_join, footprint


class SeamTopologyTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.atlas = json.loads((MAP / "atlas.json").read_text())
        cls.stitch = json.loads((MAP / "stitch.json").read_text())
        cls.review = json.loads((MAP / "seam-review.json").read_text())["comparison"]
        cls.board = HexMap(cls.atlas)

    def check_bc(self, board):
        join = next(j for j in self.stitch["joins"] if j["id"] == "BC")
        pairs = [p for p in self.review["pairs"] if p["join"] == "BC"]
        return audit_join(board, "BC", join, pairs)

    def test_four_bands_and_reciprocity(self):
        result = audit(self.atlas, self.stitch, self.review)
        self.assertEqual(result, json.loads(REPORT.read_text())["joins"])
        self.assertEqual({k: v["crossing_count"] for k, v in result.items()},
                         {"AB": 112, "BC": 100, "CD": 83, "DE": 65})
        for join, row in result.items():
            west, east = join
            self.assertIn(f"{west}0133 E {east}0101", row["crossings"])
            self.assertIn(f"{west}0233 E {east}0201", row["crossings"])
            self.assertIn(f"{west}0233 NE {east}0301", row["crossings"])
            self.assertIn(f"{west}0233 SE {east}0101", row["crossings"])
            self.assertEqual(row["directed_sides"] + sum(map(len, row["absent_sides"].values())),
                             6 * row["core_centers"])

    def test_open_coast_and_unshared_centers(self):
        self.assertEqual(footprint("AB")[0, 57], ["B5701"])
        self.assertEqual(footprint("BC")[0, 51], ["B5134"])
        self.assertEqual(footprint("BC")[0, 49], ["B4934", "C4901"])
        self.assertNotIn((3, 42), footprint("CD"))  # no D4202
        self.assertNotIn((-1, 34), footprint("DE"))  # no D3433
        self.assertNotIn((2, 33), footprint("DE"))  # no E3302
        self.assertEqual(self.board.neighbor("B5134", "SE"), "C5001")
        self.assertEqual(self.board.neighbor("C5001", "NW"), "B5134")
        self.assertEqual(self.board.neighbor("A5633", "NE"), "B5701")

    def test_missing_skipped_repeated_and_dangling_links(self):
        for target in (None, "C0202", "C0301", "C9901"):
            with self.subTest(target=target):
                board = deepcopy(self.board)
                neighbors = board.tiles["B0233"]["neighbors"]
                if target is None:
                    del neighbors["E"]
                else:
                    neighbors["E"] = target
                with self.assertRaisesRegex(ValueError, "B0233"):
                    self.check_bc(board)

    def test_missing_reverse_and_extra_incoming(self):
        board = deepcopy(self.board)
        del board.tiles["B0132"]["neighbors"]["E"]
        with self.assertRaisesRegex(ValueError, "lacks reciprocal"):
            self.check_bc(board)
        board = deepcopy(self.board)
        board.tiles["B0130"]["neighbors"]["E"] = "B0133"
        with self.assertRaisesRegex(ValueError, "unexpected incoming"):
            self.check_bc(board)

    def test_duplicate_scan_and_missing_alias(self):
        board = deepcopy(self.board)
        scans = board.tiles["C0101"]["scans"]
        scans.append(scans[0])
        with self.assertRaisesRegex(ValueError, "duplicate scan"):
            self.check_bc(board)
        scans.pop()
        scans.pop(0)
        with self.assertRaisesRegex(ValueError, "footprint"):
            self.check_bc(board)

    def test_geometrically_close_extra_center(self):
        board = deepcopy(self.board)
        scan = board.tiles["B0130"]["scans"][0]
        near = board.tiles["B0133"]["scans"][0]
        scan.update(x=near["x"] + 1, y=near["y"])
        with self.assertRaisesRegex(ValueError, "unexpected adjacent center"):
            self.check_bc(board)

    def test_out_of_band_jump(self):
        data = deepcopy(self.atlas)
        next(h for h in data["hexes"] if h["id"] == "A0103")["neighbors"]["E"] = "D0104"
        with self.assertRaisesRegex(ValueError, "unexpected cross-panel"):
            audit(data, self.stitch, self.review)
