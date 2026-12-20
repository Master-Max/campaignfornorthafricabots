"""Source checks for the two p. 174 rows used at C3920."""
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from campaign import chart_readings as cr


def read(path):
    return json.loads((cr.ROOT / path).read_bytes())


def chart(case):
    return cr.report(*cr.load(case=case, verify_source=False), case)


class FormationDiagram(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.packet = cr.load(case="19.32", verify_source=False)
        cls.diagram = cr.report(*cls.packet, "19.32")

    def test_partial_packet_and_clips(self):
        summary = cr.report(*self.packet)
        self.assertFalse(summary["source_verified"])
        self.assertEqual((summary["page"], summary["panel"]), (174, "libyan"))
        self.assertEqual([summary[k] for k in ("rows", "keys", "symbols", "reader_differences",
                                              "resolutions", "disagreements")], [2, 3, 23, 13, 13, 0])
        with patch.object(cr, "verify_crop", wraps=cr.verify_crop) as verify:
            checked = cr.report(*cr.load(174, panel="libyan"), "19.32")
        self.assertTrue(checked["source_verified"])
        self.assertEqual([call.args[2]["file"] for call in verify.call_args_list],
                         ["heading.png", "row1.png", "row2.png", "key1.png", "key2.png", "key3.png"])
        self.assertEqual(checked["source"]["clips"], read("data/chart-readings/p174/manifest.json")["clips"])
        for args in (dict(page=174, panel="full"), dict(page=148, case="19.32"), dict(case="19.320")):
            with self.assertRaises(ValueError):
                cr.load(**args, verify_source=False)
        for row, col in ((0, None), (3, 1), (2, 3), (None, 1)):
            with self.assertRaises(ValueError):
                cr.report(*self.packet, "19.32", row, col)

    def test_preserve_and_reconcile(self):
        for file in ("manifest.json", "a.json", "b.json", "assessment.json"):
            with self.subTest(file=file), tempfile.TemporaryDirectory() as tmp:
                folder = Path("data/chart-readings/p174")
                shutil.copytree(cr.ROOT / folder, Path(tmp) / folder)
                with (Path(tmp) / folder / file).open("ab") as stream:
                    stream.write(b" ")
                with self.assertRaises(ValueError):
                    cr.load(174, Path(tmp), verify_source=False)
        choices = {r["field"]: r for r in self.diagram["resolutions"]}
        second = choices["rows/1/composition/2/frame_and_interior"]
        self.assertNotEqual(second["a"], second["b"])
        self.assertEqual(second["scan"], second["b"])
        self.assertEqual(choices["key/3/symbol/above"]["b"], "(II)")
        self.assertIn("thrid regiment", self.diagram["notes"][0]["text"])
        self.assertIn("single counter", self.diagram["notes"][1]["text"])
        self.assertIn("up to three artillery battalions", self.diagram["key"][2]["text"])

    def test_symbol_columns_and_keys(self):
        units, division = self.diagram["rows"][0]
        self.assertEqual([(u["left"], u["above"], u["below"]) for u in units],
                         [("(5)", "XX", "Libyan"), ("(5)", "XX", "")])
        self.assertIn("curved", units[1]["frame_and_interior"])
        regiment = cr.report(*self.packet, "19.32", 2, 1)
        self.assertEqual(regiment["heading"], "Unit-Type")
        self.assertEqual(division[:2], regiment["value"] * 2)
        battalions = cr.report(*self.packet, "19.32", 2, 2)
        self.assertEqual(battalions["heading"], "Composition")
        infantry, anti_tank, artillery = self.diagram["key"]
        self.assertEqual(battalions["value"], [infantry["symbol"]] * 3)
        self.assertEqual(division[2:], [anti_tank["symbol"], artillery["symbol"]])
        self.assertEqual([(s["left"], s["above"]) for s in division],
                         [("(2)", "III"), ("(2)", "III"), ("0", "I"), ("1", "III")])
        self.assertEqual([s["above"] for s in artillery["inline"]], ["III", "II", "III"])
        self.assertEqual([s["left"] for s in self.diagram["notes"][1]["inline"]], ["(2)"] * 3 + ["2"])

    def test_opening_evidence(self):
        opening = self.diagram["opening"]
        links = read(opening["counter_links"])["pescatori"]
        faces = {r["id"]: r["front"] for r in read("data/counters/readings/s02-libyan/a.json")["faces"]}
        roster = chart(opening["oa"])["rows"]
        parents = links["paired"]
        division, regiment = self.diagram["rows"]
        limits = self.diagram["assignment_limits"]
        brigade_max = limits["libyan_infantry_division"]["infantry_regiments"]
        bn_max = limits["infantry_regiment"]["infantry_battalions"]
        self.assertEqual(brigade_max, division[1].count(regiment[0][0]))
        self.assertEqual(bn_max, len(regiment[1]))
        hq = parents[0]["id"]
        regiments = [r for r in parents if r["assigned_to"] == hq and r["code"] == "h"]
        self.assertEqual(len(regiments), brigade_max)
        self.assertEqual(faces[hq]["left_value"], division[0][0]["left"])
        self.assertEqual(faces[parents[9]["id"]]["left_value"], "1")
        self.assertEqual(roster[10][0:3:2], ["a", opening["extra_attachment"]])
        self.assertEqual(links["catalog_only"]["attached_to"], hq)
        self.assertEqual(chart("19.5")["rows"][19:21], [
            ["Infantry Division", "2 units.\n1 Infantry or 1 Tank."], ["Brigade/Regiment", "1 unit."]])
        qualifying = {}
        for reg in regiments:
            assigned = [p for p in parents if p["assigned_to"] == reg["id"]]
            self.assertEqual(len(assigned), bn_max)
            self.assertEqual(faces[reg["id"]]["left_value"], "(2)")
            for bn in assigned:
                self.assertEqual(roster[int(bn["row"]) - 1][2:], [bn["designation"], "x", "N", "D"])
                self.assertEqual(faces[bn["id"]]["left_value"], "1")
                if bn["designation"] == opening["detached"]:
                    self.assertEqual((bn["id"], reg["designation"]), ("s02-r03-c09", opening["assigned_to"]))
            qualifying[reg["designation"]] = sum(p["designation"] != opening["detached"] for p in assigned)
        self.assertEqual(qualifying, opening["qualifying_battalions"])
        full = sum(3 * n >= 2 * bn_max for n in qualifying.values())
        self.assertEqual(full, opening["qualifying_brigade_equivalents"])
        self.assertGreater(2 * full, brigade_max)
        points = {name: int(value) for name, _, value in chart("9.4")["rows"]
                  if name in ("Division", "Battalion")}
        self.assertEqual(opening["stacking_points"], {"2 Libyan HQ": points["Division"],
                                                     "VI/3L": points["Battalion"]})
        terrain = read("data/terrain-review/chart.json")["rows"]["r01"]
        cell = read("data/map/halfaya-readings/assessment.json")["cells"][opening["hex"]]
        self.assertEqual(cell["fill"], terrain["label"]["literal"].lower())
        self.assertEqual(opening["clear_limit"], int(terrain["stacking"]["literal"]))
        self.assertEqual(sum(opening["stacking_points"].values()), opening["clear_limit"])
