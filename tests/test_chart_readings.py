import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path

from campaign import chart_readings as cr


class Readings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.meta, cls.charts = cr.load()

    def test_summary(self):
        result = cr.report(self.meta, self.charts)
        self.assertEqual([result[k] for k in ("charts", "rows", "cells", "notes", "disagreements")],
                         [2, 13, 39, 3, 0])

    def test_queries(self):
        def query(*args):
            return cr.report(self.meta, self.charts, *args)

        self.assertEqual(query("7.2", 3)["values"],
                         ["Commonwealth", "Game-Turns 91 thru 111 incl.", "5"])
        self.assertEqual(query("7.2")["markers"]["*"], [[4, 2], [5, 2], [6, 2]])
        self.assertEqual(query("9.4")["group_spans"], [[1, 2]])
        for row, col, literal in ((1, 2, "-"), (5, 3, "0"), (5, 2, "Battalion, HQ any attached units"),
                                  (6, 3, "½ for ea. 5 or fraction thereof†"),
                                  (7, 3, "1 for ea. 5 or fraction thereof")):
            self.assertEqual(query("9.4", row, col)["value"], literal)
        for args in (("9.40",), ("7.2", 0), ("7.2", 7), ("9.4", 1, -1), ("9.4", 2, 4)):
            with self.assertRaises(ValueError):
                query(*args)

    def test_differences(self):
        other = copy.deepcopy(self.charts)
        chart = other["9.4"]
        chart["rows"][0][1] = ""
        chart["rows"][4][2] = "?"
        chart["columns"][0] = "full"
        chart["groups"][0] += " "
        chart["title"] += "!"
        chart["notes"].pop()
        chart["uncertainties"].append("blur")
        diff = cr.compare(self.meta["charts"], self.charts, other)
        self.assertEqual({d["field"] for d in diff},
                         {"title", "groups/1", "columns/1", "notes/2", "uncertainties/1",
                          "rows/1/2", "rows/5/3"})
        self.assertIn({"chart": "9.4", "field": "rows/1/2", "a": "-", "b": ""}, diff)

    def test_structure(self):
        for change in (lambda c: c.pop("7.2"), lambda c: c["9.4"]["rows"].pop(),
                       lambda c: c["9.4"]["rows"][0].pop(),
                       lambda c: c["9.4"]["rows"][0].__setitem__(0, 0),
                       lambda c: c["9.4"].update(extra=[])):
            other = copy.deepcopy(self.charts)
            change(other)
            with self.assertRaises(ValueError):
                cr.compare(self.meta["charts"], self.charts, other)
        with self.assertRaisesRegex(ValueError, "duplicate"):
            json.loads('{"7.2":1,"7.2":2}', object_pairs_hook=cr.unique)

    def test_span_and_marker_guards(self):
        chart = self.charts["9.4"]
        spec = copy.deepcopy(self.meta["charts"]["9.4"])
        spec["group_spans"] = [[1, 4]]
        with self.assertRaisesRegex(ValueError, "group span"):
            dict(cr.fields(chart, spec))
        spec["markers"]["†"] = [[7, 3]]
        with self.assertRaisesRegex(ValueError, "marker locations"):
            cr.check_notes(chart, spec)

    def test_frozen_inputs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = Path("data/chart-readings/p097")
            folder = root / path
            shutil.copytree(cr.ROOT / path, folder)
            (root / "source").mkdir()
            pdf = root / "source/CampaignNorthAfrica.pdf"
            pdf.write_bytes(b"wrong")
            with self.assertRaisesRegex(ValueError, "supplied scan"):
                cr.load(root=root)
            pdf.unlink()
            pdf.symlink_to(cr.ROOT / "source" / pdf.name)
            a = folder / "a.json"
            original = json.loads(a.read_bytes())
            for key, value in (("page", 97.0), ("reader", "b"), ("crop_sha256", "bad"),
                               ("source_sha256", "bad")):
                a.write_text(json.dumps({**original, key: value}))
                with self.assertRaisesRegex(ValueError, "identity"):
                    cr.load(root=root)
            for reader in "ab":
                file = folder / f"{reader}.json"
                data = json.loads((cr.ROOT / path / file.name).read_bytes())
                data["charts"]["9.4"]["rows"][4][2] = "-"
                file.write_text(json.dumps(data))
                with self.assertRaisesRegex(ValueError, "rows/5/3" if reader == "a" else "digests .*a.*b.*disagreements \\[\\]"):
                    cr.load(root=root)
            (folder / "assessment.json").write_text(json.dumps({**self.meta, "clip": [19, 10, 608, 248]}))
            with self.assertRaisesRegex(ValueError, "crop digest"):
                cr.load(root=root)


class AdditionalReadings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.full = cr.load(96)
        cls.lower = cr.load(97, panel="lower")

    def test_packet_selection_and_totals(self):
        for packet, expected in ((self.full, (3, 52, 112, 3, 7, 2, 0)),
                                 (self.lower, (2, 16, 149, 1, 0, 2, 0))):
            summary = cr.report(*packet)
            self.assertEqual(tuple(summary[k] for k in (
                "charts", "rows", "cells", "notes", "reader_differences", "resolutions",
                "disagreements")), expected)
        for case, page, panel in (("6.3", 96, "full"), ("15.53", 96, "full"),
                                  ("16.6", 96, "full"), ("7.2", 97, "upper"),
                                  ("9.4", 97, "upper"), ("11.4", 97, "lower"),
                                  ("12.6", 97, "lower")):
            with self.subTest(case=case):
                result = cr.report(*cr.load(case=case), case, 1, 1)
                self.assertEqual((result["page"], result["panel"]), (page, panel))
                self.assertEqual(result["source"]["sha256"], cr.DIGEST)
                self.assertEqual(set(result["readers"]), {"a", "b"})
                self.assertTrue((cr.ROOT / result["assessment"]).is_file())
        for args in (dict(page=97, case="6.3"), dict(panel="upper", case="12.6"),
                     dict(page=96, panel="lower"), dict(case="6.30"), dict(page=98)):
            with self.assertRaisesRegex(ValueError, "unknown chart"):
                cr.load(**args)

    def test_full_page_notes_body_and_header_markers(self):
        cp = cr.report(*self.full, "6.3")
        self.assertEqual([i for i, r in enumerate(cp["rows"], 1) if not r[1]], [6, 10, 18, 22])
        self.assertEqual([cp["rows"][i - 1][1] for i in (17, 23, 24, 29, 33, 39, 40)],
                         ["0", "3*", "2*", "1/3 CPA", "3/2", "5 or 10 + TEC", "10"])
        self.assertIn("−4 or worse", cp["notes"][0])
        size = cr.report(*self.full, "15.53")
        self.assertEqual(size["columns"][1], "Smaller Side Is")
        self.assertIn("Smaller Size Is", size["notes"][0])
        self.assertEqual([row[2] for row in size["rows"]], list("12480242"))
        for chart, count in ((cp, 3), (size, 4)):
            self.assertEqual(len(chart["reader_differences"]), count)
            self.assertEqual(" ".join(d["b"] for d in chart["reader_differences"]), chart["notes"][0])
            self.assertEqual(chart["resolutions"][0]["scan"], "a:notes/1")
        patrol = cr.report(*self.full, "16.6", 1, 1)
        self.assertEqual((patrol["heading"], patrol["value"]), ("DIE *", "0...3"))
        self.assertEqual(patrol["header_markers"], {"*": [1]})
        wrong = copy.deepcopy(self.full[0]["charts"]["16.6"])
        wrong["header_markers"]["*"] = [2]
        with self.assertRaisesRegex(ValueError, "header marker"):
            cr.check_notes(self.full[1]["16.6"], wrong)

    def test_printed_prose_and_lookup_labels(self):
        result = cr.report(*self.lower, "11.4", 2, 2)
        self.assertEqual(result["columns"], [])
        self.assertIsNone(result["heading"])
        self.assertEqual(result["lookup_columns"], ["Type", "Text"])
        self.assertEqual(result["lookup_heading"], "Text")
        self.assertIn("Actual Anti-armor Point = Raw Points ÷ 10", result["value"])
        self.assertEqual([r[0] for r in self.lower[1]["11.4"]["rows"]],
                         ["Barrage:", "Anti-armor:", "Close Assault"])
        self.assertIn("2:1", cr.report(*self.lower, "11.4", 3, 2)["value"])

    def test_all_printed_barrage_intervals(self):
        result = cr.report(*self.lower, "12.6")
        rows = result["rows"]
        self.assertEqual(result["note_markers"], {"*": ["notes/1"]})
        self.assertEqual(result["group_spans"], [[1, 9]])
        self.assertEqual([r[9] for r in rows],
                         ["", "Infantry", "", "", "", "Armor", "", "", "Gun", "", "", "Truck", ""])
        self.assertEqual([r[0] for r in rows[10:]], ["11...66", "-", "-"])
        self.assertEqual([r[5] for r in rows[:2]], ["11...16", "21...44"])
        self.assertEqual([r[7] for r in rows[2:4]], ["33...56", "61...66"])
        self.assertEqual(rows[2][2], "66")
        # Check all 117 positions against the original capture, including endpoint order.
        frozen = json.loads((cr.ROOT / "data/chart-readings/p097/lower-a.json").read_text())
        raw = frozen["charts"]["12.6"]["rows"]
        self.assertEqual(rows, [[value.replace("..", "...") for value in row] for row in raw])
        literals = [value for row in rows for value in row[:9]]
        self.assertEqual((literals.count("-"), literals.count("66")), (31, 1))
        self.assertEqual(sum("..." in value for value in literals), 85)
        # Verify printed coverage in sequential order, without rolling dice or resolving combat.
        sequence = [f"{a}{b}" for a in range(1, 7) for b in range(1, 7)]
        for first, stop in ((0, 4), (4, 7), (7, 10), (10, 13)):
            for column in range(9):
                covered = []
                for row in rows[first:stop]:
                    cell = row[column]
                    if cell == "-":
                        continue
                    endpoints = cell.split("...")
                    covered.extend(sequence[sequence.index(endpoints[0]):sequence.index(endpoints[-1])+1])
                self.assertEqual(covered, sequence, (first, column))

    def test_resolution_cannot_mask_other_differences(self):
        meta = copy.deepcopy(self.full[0])
        folder = cr.ROOT / "data/chart-readings/p096"
        charts = {r: json.loads((folder / f"{r}.json").read_bytes())["charts"] for r in "ab"}

        def checked():
            return cr.reconcile(meta, charts, cr.compare(meta["charts"], **charts))

        charts["b"]["6.3"]["rows"][22][1] = "3"
        with self.assertRaisesRegex(ValueError, "unaccounted.*rows/23/2"):
            checked()
        charts["b"]["6.3"]["rows"][22][1] = "3*"
        charts["b"]["6.3"]["notes"][1] += "!"
        with self.assertRaisesRegex(ValueError, "segmentation"):
            checked()
        charts["b"]["6.3"]["notes"][1] = charts["b"]["6.3"]["notes"][1][:-1]
        meta["resolutions"].pop()
        with self.assertRaisesRegex(ValueError, "unaccounted"):
            checked()

    def test_frozen_lower_captures_and_scan_decisions(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = Path("data/chart-readings/p097")
            shutil.copytree(cr.ROOT / folder, root / folder)
            (root / "source").symlink_to(cr.ROOT / "source", target_is_directory=True)
            a = root / folder / "lower-a.json"
            a.write_text(a.read_text().replace("11..53", "11..54"))
            with self.assertRaisesRegex(ValueError, "changed reader digests.*rows/1/1"):
                cr.load(root=root, case="12.6")
            path = root / folder / "lower-assessment.json"
            data = json.loads(path.read_text())
            data["resolutions"][1]["scan"] = "–"
            path.write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "changed assessment digest"):
                cr.load(root=root, case="12.6")
