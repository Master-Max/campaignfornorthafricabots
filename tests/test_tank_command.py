"""Italian organization at arrival, p. 149 upper panel only."""
import copy
import json
import unittest

from campaign import chart_readings as cr


CASE = "4.44b Libyan Tank Command"


class TankCommand(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.packet = cr.load(case=CASE, verify_source=False)
        cls.chart = cr.report(*cls.packet, CASE)

    def test_scope_and_selectors(self):
        summary = cr.report(*self.packet)
        self.assertEqual(tuple(summary[k] for k in (
            "page", "panel", "charts", "rows", "cells", "notes", "reader_differences",
            "resolutions", "disagreements", "source_verified")),
            (149, "tank-command", 1, 12, 72, 4, 14, 13, 0, False))
        self.assertEqual(self.chart["printed_case"], "4.44b")
        self.assertEqual(cr.load(149, verify_source=False), self.packet)
        for args in ({"case": "4.44b"}, {"case": "4.44b", "page": 149},
                     {"case": CASE, "page": 148}, {"case": CASE, "panel": "pescatori"},
                     {"case": "4.44b Pescatori", "page": 149}):
            with self.subTest(args=args), self.assertRaisesRegex(ValueError, "unknown chart"):
                cr.load(**args, verify_source=False)

    def test_pdf_reproduces_reader_png_and_rgb(self):
        meta, charts = cr.load(149, panel="tank-command")
        self.assertTrue(meta["source_verified"])
        self.assertEqual(charts, self.packet[1])
        source = self.chart["source"]
        self.assertEqual(source["clip"], [65, 0, 556, 287])
        self.assertEqual(source["reader_png_sha256"],
                         "d17137b0737d785f7e391fed3a7ff54f31e62faa4db29d4e7228b0d5bc352dc3")
        self.assertEqual(source["crop_sha256"],
                         "881a68f14493f1bf02e64dbd546643d3abf1b774c3b432d9f33495ab6539c88d")
        for key in ("crop_sha256", "reader_png_sha256"):
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, "digest mismatch"):
                cr.verify_crop(cr.ROOT / source["pdf"], 149, dict(meta, **{key: "bad"}))

    def test_hierarchy_and_equipment(self):
        self.assertEqual(self.chart["title"], "The Libyan Tank Command (Babini Gruppo Corazzato) (a)")
        headings = ["Notes", "Unit", "Counter Abbreviation", "ID Code", "TOE & Weapon System(s)", "Arrives"]
        names = {1: "Libyan Tank Command HQ", 2: "  Aresca (1st) Regt HQ", 7: "  Trivioli (2nd) Regt HQ"}
        abbreviations = ["LTC", "Aresca", "XXI(L)", "LXII(L)", "LXIII(L)", "I(M)",
                         "Trvli", "IX(L)", "XX(L)", "LX(L)", "LXI(L)", "II(M)"]
        for i, abbreviation in enumerate(abbreviations, 1):
            note = "b" if i in (4, 5, 6, 8, 12) else "c" if i == 10 else ""
            code = "d" if i in names else "l" if i in (6, 12) else "k"
            weapon = {"d": "1 × CV33", "k": "9 × CV33", "l": "7 × M11/39"}[code]
            values = [note, names.get(i, f"    {abbreviation} Tank Bn"), abbreviation, code,
                      "1 × M11/39" if i == 1 else weapon, "D"]
            for j, value in enumerate(values, 1):
                cell = cr.report(*self.packet, CASE, i, j)
                self.assertEqual((cell["heading"], cell["value"]), (headings[j - 1], value), (i, j))
        self.assertEqual(self.chart["uncertainties"], [])
        self.assertEqual({d["field"] for d in self.chart["reader_differences"]},
                         {f"rows/{i}/5" for i in range(1, 13)} | {"uncertainties/1", "uncertainties/2"})

    def test_attachments_remain_separate_from_original_assignment(self):
        morale, a, b, c = self.chart["notes"]
        self.assertEqual(morale, "Basic Morale: 0")
        self.assertIn("on paper only", a)
        self.assertTrue(b.endswith("II(M) = Maletti; IX(L) = 2nd Libyan Infantry Division; "
                                   "I(M) = 1st CCNN; LXII(L) = 62 Marmarica; and the LXIII(L) = 63 Cirene."))
        self.assertEqual(c, "c = One company began the campaign attached to the Maletti.")
        conflict = self.chart["rule_conflict"]
        self.assertEqual((conflict["id"], conflict["status"]), ("setup/aresca-battalion", "unresolved"))
        pescatori = cr.report(*cr.load(148, verify_source=False), "4.44b Pescatori", 11)
        self.assertEqual(pescatori["values"][2:], ["IX(L)", "", "", "D"])
        self.assertEqual(self.chart["rows"][7][2:], ["IX(L)", "k", "9 × CV33", "D"])
        september = json.loads((cr.ROOT / "data/external/sep1979-formations/assessment.json").read_bytes())
        for number, row_id, i in (("62", "sep1979-62-14", 4), ("63", "sep1979-63-15", 5)):
            self.assertIn(row_id, self.chart["amendments"])
            entry = september["formations"][number]["rows"][row_id]
            self.assertEqual((entry["note"], entry["id_code"], entry["toe"]), ("a", "", ""))
            self.assertEqual(self.chart["rows"][i - 1][2:], [entry["abbreviation"], "k", "9 × CV33", "D"])

    def test_unresolved_or_shared_change_fails(self):
        meta, _ = self.packet
        folder = (cr.ROOT / meta["assessment"]).parent
        raw = {r: json.loads((folder / f"{r}.json").read_bytes())["charts"] for r in "ab"}
        for i in range(len(meta["resolutions"])):
            bad = copy.deepcopy(meta)
            bad["resolutions"].pop(i)
            with self.subTest(i=i), self.assertRaises(ValueError):
                cr.reconcile(bad, raw, meta["reader_differences"])
        for i, j, value in ((3, 3, "XX(L)"), (6, 4, "1"), (9, 1, "b"), (12, 4, "1")):
            changed = copy.deepcopy(raw)
            for capture in changed.values():
                capture["4.44b"]["rows"][i - 1][j - 1] = value
            with self.subTest(i=i), self.assertRaisesRegex(ValueError, "changed reading|marker locations"):
                cr.reconcile(meta, changed, meta["reader_differences"])
