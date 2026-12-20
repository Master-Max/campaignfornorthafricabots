"""Selected Italian unit ratings and their C3920 organization and weapons."""
import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from campaign import chart_readings as cr


CASE = "4.46b C3920"
FOLDER = Path("data/chart-readings/p169")


class ItalianRatings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.packet = cr.load(case=CASE, verify_source=False)
        cls.chart = cr.report(*cls.packet, CASE)

    def test_scope_and_source(self):
        summary = cr.report(*self.packet)
        self.assertFalse(summary["source_verified"])
        self.assertEqual([summary[k] for k in ("page", "panel", "rows", "cells", "notes",
                                              "reader_differences", "resolutions", "disagreements")],
                         [169, "c3920", 5, 50, 4, 3, 1, 0])
        with patch.object(cr, "verify_crop", wraps=cr.verify_crop) as verify:
            checked = cr.report(*cr.load(169, panel="c3920"), CASE)
        self.assertTrue(checked["source_verified"])
        clips = json.loads((cr.ROOT / FOLDER / "manifest.json").read_bytes())["clips"]
        self.assertEqual(checked["source"]["clips"], clips)
        self.assertEqual([c["page"] for c in clips], [169] * 7 + [170] * 6)
        self.assertEqual([call.args[1:] for call in verify.call_args_list],
                         [(c["page"], c) for c in clips])
        for args in (dict(case="4.46b"), dict(page=169, panel="full"), dict(page=136, case=CASE),
                     dict(page=170, case=CASE)):
            with self.assertRaises(ValueError):
                cr.load(**args, verify_source=False)
        with self.assertRaises(ValueError):
            cr.report(*self.packet, CASE, 6)

    def test_frozen_inputs_and_segment_boundaries(self):
        for file in ("a.json", "b.json", "manifest.json", "assessment.json"):
            with self.subTest(file=file), tempfile.TemporaryDirectory() as tmp:
                folder = Path(tmp) / FOLDER
                shutil.copytree(cr.ROOT / FOLDER, folder)
                with (folder / file).open("ab") as stream:
                    stream.write(b" ")
                with self.assertRaises(ValueError):
                    cr.load(169, Path(tmp), verify_source=False)
        notes = self.chart["notes"]
        self.assertEqual([d["field"] for d in self.chart["reader_differences"]],
                         ["notes/1", "notes/2", "notes/3"])
        self.assertTrue(notes[1].startswith("* = The unit retains"))
        self.assertTrue(notes[2].startswith("+ = The unit was historically"))
        self.assertTrue(notes[3].startswith("2) Beginning with the 1/75"))
        self.assertIn("possess Ammo and non-parenthesized", notes[0])
        original = [json.loads((cr.ROOT / FOLDER / f"{r}.json").read_bytes()) for r in "ab"]
        for mutation, error in (("headings", "headings"), ("notes", "segmentation"), ("rows", "reading")):
            changed = copy.deepcopy(original)
            for reader in changed:
                reader.pop("reader")
                reader.pop("manifest_sha256")
                if mutation == "headings":
                    reader["headings"]["170"][1] = "ID"
                elif mutation == "rows":
                    reader["rows"][4][1] = "ij"
            if mutation == "notes":
                changed[1]["notes"][1] += " Extra."
            with self.subTest(mutation=mutation), patch.object(cr, "manifest_readings", return_value=changed):
                with self.assertRaisesRegex(ValueError, error):
                    cr.italian_ratings(cr.ROOT / FOLDER, copy.deepcopy(self.packet[0]))

    def test_rows_and_opening_links(self):
        opening = self.chart["opening"]
        oa = cr.load(case=opening["oa"], verify_source=False)[1][opening["oa"]]["rows"]
        guns = cr.load(case=opening["weapons"], verify_source=False)[1][opening["weapons"]]["rows"]
        groups = ["Headquarters", "Headquarters", "Tank Bn-Eq", "Infantry Bn-Eq", "ArtilleryBn-Eq"]
        for i, (code, cpa, maximum) in enumerate(zip(
                ["b", "h", "k", "x", "jj"], ["30", "20*", "30", "10", "15"],
                ["(1)", "–\n1", "–\n9", "5", "–\n12"], strict=True), 1):
            cell = cr.report(*self.packet, CASE, i, 10)
            self.assertEqual(cell["row_source"]["page"], 170 if i == 5 else 169)
            self.assertEqual(cell["row_group_heading"], groups[i - 1])
            self.assertEqual((cell["values"][1], cell["values"][2].splitlines()[0], cell["value"]),
                             (code, cpa, maximum))
            for n in opening[code]["oa_rows"]:
                if code == "k":
                    self.assertEqual(oa[n - 1][2:5], ["IX(L)", "", ""])
                else:
                    self.assertEqual(oa[n - 1][3], code)
        b, h, k, x, jj = self.chart["rows"]
        self.assertEqual((b[8], x[8]), ("0/(1)", "1/1"))
        self.assertEqual(sum(r[3:5] == ["x", "N"] for r in oa) * int(x[9]), 30)
        self.assertEqual((h[2].splitlines()[0], guns[5][:2]), ("20*", ["65/17 Gun", "15"]))
        self.assertEqual((k[2].splitlines()[0], guns[0][:2]), ("30", ["CV 33(L3/35)", "25"]))
        self.assertEqual([r[1] for r in guns[8:10]], ["15", "15"])
        self.assertEqual(int(jj[9].splitlines()[1]), 9 + 3)
        issues = json.loads((cr.ROOT / "data/ambiguities/italian-ratings.json").read_bytes())
        for name in ("tank_cpa", "augmentation"):
            issue = issues[self.chart["interpretations"][name]["id"]]
            self.assertIsNone(issue["issue"]["disposition"])
            self.assertEqual(issue["chart"], self.chart["assessment"])
