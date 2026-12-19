from contextlib import redirect_stdout
from io import StringIO
import json
import unittest

from ingestion import september_scan as scan


class SeptemberScanTest(unittest.TestCase):
    def setUp(self):
        self.data = json.loads(scan.CROSSWALK.read_bytes())
        self.raw = scan.INDEX.read_bytes()
        self.index = scan.check(self.data, self.raw)
        self.rows = self.data["entries"]

    def test_complete_print_order(self):
        self.assertEqual(len(self.rows), 119)
        self.assertEqual([r["id"][-3:] for r in self.rows if "continues" in r],
                         ["013", "067", "109", "113"])
        self.assertEqual(self.rows[90]["retyping"]["continues"], {"page": 3, "column": 2})
        self.assertEqual([r["page"] for r in self.rows], [1] * 47 + [2] * 59 + [4] * 13)
        self.assertEqual([r["item"] for r in scan.find(self.data, self.index, "4.44b")],
                         list("123456"))

    def test_find(self):
        for term, suffix in [("63.41", "118"), ("[62.41]", "118"), ("4.43a", "007"),
                             ("15.25", "033"), ("41.65B", "083"), ("41.5", "082"),
                             ("sep1979-119", "119"), ("001", "001")]:
            with self.subTest(term=term):
                output = StringIO()
                with redirect_stdout(output):
                    self.assertEqual(scan.main(["find", term]), 0)
                result, = json.loads(output.getvalue())["matches"]
                self.assertEqual(result["id"], f"sep1979-{suffix}")
                self.assertEqual(result["id"], result["index"]["id"])
        with redirect_stdout(StringIO()):
            self.assertEqual(scan.main(["find", "41"]), 1)

    def test_layers(self):
        for n, printed, retyped in [(52, "1R", "IR"), (67, "an incoming", "Air incoming"),
                                    (79, "IL", "1L"), (90, "Ju88D", "Ju8SD"),
                                    (110, "available trucks", "his trucks"),
                                    (112, "2S01", "2501"), (118, "Benghazi", "Beghazi")]:
            diff = self.rows[n - 1]["difference"]
            self.assertIn(printed, diff["print"])
            self.assertIn(retyped, diff["retyping"])
        self.assertEqual([r["id"][-3:] for r in self.rows if r.get("uncertain_glyph")],
                         ["052", "079", "112", "114"])
        self.assertIn("March III", self.rows[62]["print_summary"])
        self.assertIn("March IV", self.rows[63]["print_summary"])

    def test_reject_stale_inputs(self):
        with self.assertRaises(ValueError):
            scan.check(self.data, self.raw + b" ")
        with self.assertRaises(ValueError):
            scan.check_pdf(scan.INDEX, scan.SCAN_SHA)
        self.data["print_source"]["sha256"] = "0" * 64
        with self.assertRaises(ValueError):
            scan.check(self.data, self.raw)

    def test_reject_broken_links(self):
        for n, key in [(12, "continues"), (90, "retyping"), (9, "item"),
                       (107, "column"), (1, "locator"), (28, "id")]:
            with self.subTest(n=n, key=key):
                old = self.rows[n][key]
                self.rows[n][key] = {}
                with self.assertRaises(ValueError):
                    scan.check(self.data, self.raw)
                self.rows[n][key] = old
        self.rows.pop()
        with self.assertRaises(ValueError):
            scan.check(self.data, self.raw)
