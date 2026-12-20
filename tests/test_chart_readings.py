import copy
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from fractions import Fraction
from pathlib import Path

from campaign import chart_readings as cr


class ExtractedLookups(unittest.TestCase):
    def test_capacity_rejects_shared_transcription_change(self):
        meta, charts = cr.load(case="56.5", verify_source=False)
        for key, index, value in (("columns", 2, "Plus"), ("notes", 0, "Round down."),
                                  ("rows", 1, ["B", "7,000", "+", "1,500 × Die Roll"])):
            with self.subTest(field=key):
                changed = copy.deepcopy(charts)
                changed["56.5"][key][index] = value
                with self.assertRaisesRegex(ValueError, "changed reading"):
                    cr.reconcile(meta, {"a": changed, "b": copy.deepcopy(changed)}, [])

    def test_air_tables_sequence_coverage(self):
        sequence = [x + y for x in "123456" for y in "123456"]
        for page, case, totals, coverage in (
            (107, "41.5", (1, 34, 408, 0, 14, 3), (7, 11, 2772, 178, 191, 5)),
            (108, "46.3", (4, 36, 278, 5, 99, 4), (3, 10, 1080, 75, 97, 8)),
        ):
            packet = cr.load(page, verify_source=False)
            summary = cr.report(*packet)
            self.assertEqual(tuple(summary[k] for k in ("charts", "rows", "cells", "notes",
                                                       "reader_differences", "resolutions")), totals)
            chart = cr.report(*packet, case)
            self.assertEqual(tuple(chart["coverage"][k] for k in
                                   ("blocks", "bands", "combinations", "dashes", "ranges",
                                    "singletons")), coverage)
            self.assertEqual(coverage[3], sum(r.count("-") for r in chart["rows"]))
            self.assertEqual(chart["coverage"]["exceptions"], [])
            for start, end in chart["row_group_spans"]:
                for j in range(coverage[1]):
                    labels = []
                    for row in chart["rows"][start-1:end]:
                        if row[j] == "-":
                            continue
                        ends = row[j].split("...")
                        self.assertIn(len(ends), (1, 2))
                        lo, hi = sequence.index(ends[0]), sequence.index(ends[-1])
                        self.assertLessEqual(lo, hi)
                        labels.extend(sequence[lo:hi+1])
                    self.assertEqual(labels, sequence, (case, start, j+1))

    def test_bombardment_scales_and_key(self):
        packet = cr.load(case="41.5", verify_source=False)
        fourth = cr.report(*packet, "41.5", 1, 4)
        self.assertEqual(fourth["weapon_headings"], {
            "Torpedo Pointsᵃ": "25...50", "Barrage Pointsᵇ": "7,89,10", "Bomb Points": "81...120"})
        for column, label in ((10, "1+"), (11, "")):
            cell = cr.report(*packet, "41.5", 19, column)
            self.assertEqual(cell["weapon_headings"]["Barrage Pointsᵇ"], label)
            self.assertEqual(cell["row_group_heading"],
                             "Trucks, Flak Suppression, Combat Units, Commonwealth Fleet")
        self.assertEqual(fourth["amended_barrage_columns"],
                         [f"{i},{i+1}" for i in range(1, 21, 2)] + ["21+"])
        self.assertEqual(fourth["rule_conflict"]["status"], "unresolved")
        road = cr.report(*packet, "41.5", 18, 12)
        self.assertEqual((road["row_group_heading"], road["heading"], road["value"]),
                         ("Road", "Result", "Destroyed"))
        self.assertNotIn("weapon_headings", road)
        other = cr.load(case="41.5 key", verify_source=False)
        key = cr.report(*other, "41.5 key")
        self.assertEqual(road["linked_key"], key)
        self.assertEqual(key["shape"], [0, 0])
        self.assertIn("Road: Reduced to a Track", key["notes"][0])
        self.assertIn("Bomb Points by 25%", key["notes"][0])
        with self.assertRaisesRegex(ValueError, "row out of range"):
            cr.report(*other, "41.5 key", 1)

    def test_flak_ammunition_and_truck_months(self):
        packet = cr.load(108, verify_source=False)
        flak = cr.report(*packet, "46.3", 7, 10)
        self.assertEqual((flak["heading"], flak["group_heading"]), ("37+", "Number of Flak Points"))
        self.assertIn("Aborted", flak["row_group_heading"])
        self.assertNotIn("group_heading", cr.report(*packet, "46.3", 15, 11))
        self.assertIn("24 aircraft shift one column", flak["notes"][0])
        self.assertEqual(flak["correction"], "sep1979-095")
        for row, group, charge in ((7, "Played", "TacAir Bombload"), (14, "Abstracted", "Bombload")):
            ammo = cr.report(*packet, "50.2", row, 2)
            self.assertEqual(ammo["row_group_heading"], "Logistics Game " + group)
            self.assertEqual((ammo["value"], ammo["correction"]), (charge, "sep1979-101"))
        months = cr.report(*packet, "58.5", 1, 11)
        self.assertEqual((months["heading"], months["group_heading"], months["value"]),
                         ("Oct", "Month", "6/2"))
        rates = [v for row in packet[1]["58.5"]["rows"] for v in row[1:]]
        self.assertEqual(rates[:9] + rates[37:], ["-"] * 20)
        for value in rates[9:37]:
            self.assertRegex(value, r"^[0-9]+/[0-9]+$")
        self.assertEqual(rates[36], "2/4")

    def test_air_capture_and_key_failures(self):
        for page in (107, 108):
            meta, _ = cr.load(page, verify_source=False)
            directory = cr.ROOT / f"data/chart-readings/p{page}"
            raw = {r: json.loads((directory / f"{r}.json").read_bytes())["charts"] for r in "ab"}
            for i in range(len(meta["resolutions"])):
                bad = copy.deepcopy(meta)
                bad["resolutions"].pop(i)
                with self.assertRaises(ValueError):
                    cr.reconcile(bad, raw, meta["reader_differences"])
            if page == 107:
                raw["b"]["41.5"]["groups"][3]["last_row"] = 6
                with self.assertRaisesRegex(ValueError, "row group"):
                    cr.compare(meta["charts"], **raw)
            else:
                raw["b"]["46.3"]["rows"][0][6] = "0"
                with self.assertRaisesRegex(ValueError, "dash mask"):
                    cr.reconcile(meta, raw, cr.compare(meta["charts"], **raw))
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for p in (107, 108):
                folder = Path(f"data/chart-readings/p{p}")
                shutil.copytree(cr.ROOT / folder, root / folder)
            key = root / "data/chart-readings/p108/b.json"
            key.write_bytes(key.read_bytes() + b" ")
            with self.assertRaisesRegex(ValueError, "reader digests"):
                cr.load(107, root=root, verify_source=False)

    def test_without_source_or_pdf_library(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ("campaign/__init__.py", "ingestion/chart_readings.py"):
                (root / name).parent.mkdir()
                shutil.copyfile(cr.ROOT / name, root / name)
            folder = Path("data/chart-readings/p110")
            shutil.copytree(cr.ROOT / folder, root / folder)
            cmd = [sys.executable, "-S", "-m", "campaign.chart_readings", "54.5", "12", "2"]
            result = json.loads(subprocess.check_output(cmd, cwd=root))
            self.assertEqual((result["value"], result["source_verified"]), ("1/10", False))
            strict = subprocess.run([*cmd, "--verify-source"], cwd=root, capture_output=True, text=True)
            self.assertNotEqual(strict.returncode, 0)
            self.assertIn("CampaignNorthAfrica.pdf", strict.stderr)
            with self.assertRaises(FileNotFoundError):
                cr.load(110, root=root)
            for file in ("a.json", "b.json", "assessment.json"):
                path = root / folder / file
                saved = path.read_bytes()
                path.write_bytes(saved + b" ")
                failed = subprocess.run(cmd, cwd=root, capture_output=True, text=True)
                self.assertNotEqual(failed.returncode, 0)
                self.assertIn("digest", failed.stderr)
                path.write_bytes(saved)


class Readings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.meta, cls.charts = cr.load()

    def test_summary(self):
        result = cr.report(self.meta, self.charts)
        self.assertTrue(result["source_verified"])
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
        cls.p98 = cr.load(98)
        cls.p99 = cr.load(99)
        cls.p100 = cr.load(100)
        cls.p101 = cr.load(101)
        cls.p102 = cr.load(102)
        cls.p103 = cr.load(103)
        cls.p104 = cr.load(104)
        cls.p105 = cr.load(105)
        cls.p106 = cr.load(106)
        cls.p109 = cr.load(109)
        cls.p110 = cr.load(110)
        cls.p133 = cr.load(133)
        cls.p138 = cr.load(138)
        cls.p172 = cr.load(172)
        cls.p173 = cr.load(173)
        cls.p142 = cr.load(142)
        cls.p148 = cr.load(148)
        cls.p177 = cr.load(177)
        cls.p179 = cr.load(179)
        cls.capacity = cr.load(179, panel="capacity")
        cls.lower = cr.load(97, panel="lower")

    def test_packet_selection_and_totals(self):
        for packet, expected in ((self.full, (3, 52, 112, 3, 7, 2, 0)),
                                 (self.p98, (5, 29, 368, 7, 3, 3, 0)),
                                 (self.p99, (1, 25, 500, 4, 5, 5, 0)),
                                 (self.p100, (4, 39, 352, 4, 0, 2, 0)),
                                 (self.p101, (3, 67, 118, 7, 34, 12, 0)),
                                 (self.p102, (3, 31, 120, 11, 11, 3, 0)),
                                 (self.p103, (4, 30, 136, 15, 4, 2, 0)),
                                 (self.p104, (1, 18, 108, 2, 5, 2, 0)),
                                 (self.p105, (5, 21, 101, 12, 19, 11, 0)),
                                 (self.p106, (7, 23, 171, 8, 5, 5, 0)),
                                 (self.p109, (4, 11, 93, 17, 5, 5, 0)),
                                 (self.p110, (2, 25, 80, 10, 4, 4, 0)),
                                 (self.p133, (1, 26, 260, 8, 0, 1, 0)),
                                 (self.p138, (1, 32, 320, 4, 1, 2, 0)),
                                 (self.p172, (1, 21, 210, 5, 3, 5, 0)),
                                 (self.p173, (1, 28, 280, 6, 8, 6, 0)),
                                 (self.p142, (1, 6, 24, 2, 2, 1, 0)),
                                 (self.p148, (1, 11, 66, 2, 5, 4, 0)),
                                 (self.p177, (1, 6, 48, 1, 1, 1, 0)),
                                 (self.p179, (1, 3, 39, 1, 0, 0, 0)),
                                 (self.capacity, (1, 7, 28, 1, 0, 0, 0)),
                                 (self.lower, (2, 16, 149, 1, 0, 2, 0))):
            summary = cr.report(*packet)
            self.assertEqual(tuple(summary[k] for k in (
                "charts", "rows", "cells", "notes", "reader_differences", "resolutions",
                "disagreements")), expected)
        for case, page, panel in (("6.3", 96, "full"), ("15.53", 96, "full"),
                                  ("16.6", 96, "full"), ("7.2", 97, "upper"),
                                  ("9.4", 97, "upper"), ("11.4", 97, "lower"),
                                  ("12.6", 97, "lower"), ("14.6", 98, "full"),
                                  ("15.89", 98, "full"), ("27.93", 98, "full"),
                                  ("16.7", 98, "full"), ("16.8", 98, "full"),
                                  ("15.79", 99, "full"), ("17.4", 100, "full"),
                                  ("17.6", 100, "full"), ("52.8", 100, "full"),
                                  ("40.8", 100, "full"), ("19.5", 101, "full"),
                                  ("39.5", 101, "full"), ("29.61", 101, "full"),
                                  ("20.3", 102, "full"), ("21.38", 102, "full"),
                                  ("22.15", 102, "full"),
                                  ("22.44", 103, "full"), ("22.8", 103, "full"),
                                  ("29.7", 103, "full"), ("27.91", 103, "full"),
                                  ("24.17", 104, "full"), ("24.18", 105, "full"),
                                  ("35.23", 105, "full"), ("38.37 A", 105, "full"),
                                  ("38.37 B", 105, "full"), ("45.6", 105, "full"),
                                  ("40.4", 106, "full"), ("42.27", 106, "full"),
                                  ("49.19", 106, "full"), ("41.39", 106, "full"),
                                  ("45.4", 106, "full"), ("46.4", 106, "full"),
                                  ("45.5", 106, "full"), ("52.7", 109, "full"),
                                  ("54.12", 109, "full"), ("54.17", 109, "full"),
                                  ("54.2", 109, "full"), ("54.5", 110, "full"),
                                  ("55.3", 110, "full"), ("4.46a", 133, "full"),
                                  ("4.47", 138, "full"),
                                  ("4.48", 172, "full"), ("4.49", 173, "full"),
                                  ("32.47", 142, "supply"), ("4.44b Pescatori", 148, "pescatori"),
                                  ("32.46", 177, "supply"),
                                  ("56.4", 179, "convoy"), ("56.5", 179, "capacity")):
            with self.subTest(case=case):
                result = cr.report(*cr.load(case=case), case, 1, 1)
                self.assertEqual((result["page"], result["panel"]), (page, panel))
                self.assertEqual(result["source"]["sha256"], cr.DIGEST)
                self.assertEqual(set(result["readers"]), {"a", "b"})
                self.assertTrue((cr.ROOT / result["assessment"]).is_file())
        for args in ({"page": 97, "case": "6.3"}, {"panel": "upper", "case": "12.6"},
                     {"page": 96, "panel": "lower"}, {"case": "6.30"}, {"page": 99, "panel": "lower"},
                     {"page": 100, "case": "19.5"}, {"page": 101, "panel": "upper"},
                     {"case": "56.4", "panel": "capacity"}, {"case": "56.5", "panel": "convoy"},
                     {"case": "4.44b"}, {"case": "4.44b Pescatori", "page": 149},
                     {"case": "4.44b Pescatori", "panel": "full"},
                     {"case": "38.37"}, {"page": 98, "panel": "upper"}, {"page": 97, "case": "16.8"}):
            with self.assertRaisesRegex(ValueError, "unknown chart"):
                cr.load(**args)

    def test_p98_dice_units_and_markers(self):
        self.assertEqual(cr.load(panel="full")[0]["page"], 96)
        anti = cr.report(*self.p98, "14.6")
        self.assertEqual(anti["columns"], ["DICE", "0*", *map(str, range(1, 16)), "16+"])
        self.assertEqual([r[0] for r in anti["rows"]],
                         [f"{a}{b},{a}{b+1}" for a in "123456" for b in (1, 3, 5)])
        self.assertEqual(sum(r.count("-") for r in anti["rows"]), 20)
        self.assertEqual(anti["rows"][-1][-1], "32")
        self.assertEqual(anti["header_markers"], {"*": [2]})
        self.assertEqual(anti["note_markers"], {"Nr": ["notes/1"]})
        self.assertIn("1...4 Raw Anti-Armor Points", anti["notes"][0])
        self.assertIn("Armor Protection Points", anti["unit"])
        self.assertIn("11 or 12 is unaffected", anti["notes"][1])
        self.assertTrue(anti["notes"][2].endswith("treated as zero Anti-Armor Points."))
        for case, row in (("15.89", ["% Prisoners", "10", "25", "33", "50", "50", "75"]),
                          ("27.93", ["% Planes:", "0", "10", "25", "25", "33", "50"])):
            result = cr.report(*self.p98, case)
            self.assertEqual(result["columns"], ["DIE", *"123456"])
            self.assertEqual(result["rows"], [row])
            self.assertEqual(result["markers"], {"%": [[1, 1]]})
        patrol = cr.report(*self.p98, "16.7")
        self.assertEqual(patrol["note_markers"], {"#": ["notes/1"]})
        self.assertEqual([r[0] for r in patrol["rows"]], list("123456"))
        self.assertEqual(patrol["rows"][-1], ["6", "3", "4", "All"])
        loss = cr.report(*self.p98, "16.8", 2, 2)
        self.assertEqual((loss["heading"], loss["value"]), ("Killed / Captured", "0 / 1*"))
        self.assertEqual(loss["markers"], {"*": [[2, 2]]})
        self.assertEqual(self.p98[1]["16.8"]["rows"],
                         [["1...4", "0 / 0"], ["5", "0 / 1*"], ["6", "1 / 0"]])
        self.assertIn("1 TOE Strength Point Killed", loss["notes"][0])

    def test_p98_group_resolutions(self):
        meta, result = self.p98
        folder = cr.ROOT / "data/chart-readings/p098"
        raw = {r: json.loads((folder / f"{r}.json").read_bytes())["charts"] for r in "ab"}
        self.assertEqual(result, raw["b"])
        for case, end in (("14.6", 18), ("16.7", 4), ("16.8", 2)):
            chart = cr.report(*self.p98, case)
            self.assertEqual(chart["group_spans"], [[2, end]])
            diff, = chart["reader_differences"]
            self.assertEqual(diff["field"], "groups/1")
            self.assertEqual(diff["a"], {"label": diff["b"], "columns": chart["columns"][1:]})
            self.assertEqual(chart["groups"], [chart["resolutions"][0]["scan"]])
        for reader, field, change, error in (
                ("a", "groups", lambda g: g[0]["columns"].reverse(), "group columns"),
                ("a", "groups", lambda g: g[0].update(extra=True), "group columns"),
                ("a", "groups", lambda g: g[0].update(label="Points"), "group label"),
                ("b", "groups", lambda g: g.clear(), "group count"),
                ("b", "groups", lambda g: g.append("Points"), "group count"),
                ("b", "groups", lambda g: g.__setitem__(0, "Points"), "group label"),
                ("b", "rows", lambda rows: rows[0].__setitem__(1, "0"), "unaccounted.*rows/1/2"),
                ("b", "notes", lambda notes: notes.pop(), "unaccounted.*notes/3")):
            charts = copy.deepcopy(raw)
            change(charts[reader]["14.6"][field])
            with self.subTest(error=error), self.assertRaisesRegex(ValueError, error):
                cr.reconcile(meta, charts, cr.compare(meta["charts"], **charts))
        bad = copy.deepcopy(meta)
        bad["resolutions"][0]["scan"] = "Points"
        with self.assertRaisesRegex(ValueError, "group label"):
            cr.reconcile(bad, raw, meta["reader_differences"])
        with self.assertRaisesRegex(ValueError, "stale group"):
            cr.reconcile(meta, raw, [])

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

    def test_close_assault_scan(self):
        result = cr.report(*self.p99, "15.79")
        rows = result["rows"]
        self.assertEqual(result["groups"], ["Final Close Assault Differential", "Overrun"])
        self.assertEqual(result["group_spans"], [[2, 16], [17, 19]])
        self.assertEqual(rows[11], ["Dfndr. Losses", *result["columns"][1:-1], "Dfndr. Losses"])
        for i, heading in ((1, "Attkr. Losses"), (13, "Dfndr. Losses")):
            for j in (1, 20):
                self.assertEqual(cr.report(*self.p99, "15.79", i, j)["heading"], heading)
                self.assertEqual([r[j-1] for r in rows[i-1:i+8]],
                                 ["50%", "40%", "30%", "25%", "20%", "15%", "10%", "5%", "0"])
        self.assertEqual(sum(r.count("-") for r in rows), 152)
        self.assertEqual(sum(r.count("") for r in rows), 18)
        self.assertEqual([r[:3] for r in rows[22:]],
                         [[label, "", "-"] for label in ("Retreat: 1Hex", "2 Hexes", "3 Hexes")])
        self.assertEqual(rows[22][-1], "RETREAT: 1 Hex")
        self.assertIn("(15.7)", result["notes"][0])
        self.assertIn("ragne", result["notes"][2])
        self.assertTrue(result["notes"][-1].endswith("an Involuntary Retreat."))

    def test_close_assault_resolutions(self):
        meta, result = self.p99
        folder = cr.ROOT / "data/chart-readings/p099"
        raw = {r: json.loads((folder / f"{r}.json").read_bytes())["charts"] for r in "ab"}
        original = copy.deepcopy(raw)
        differences = meta["reader_differences"]
        self.assertEqual(cr.reconcile(meta, raw, differences), result)
        self.assertEqual(raw, original)
        self.assertEqual(result["15.79"]["rows"], raw["a"]["15.79"]["rows"])
        self.assertEqual(result["15.79"]["notes"], raw["a"]["15.79"]["notes"][:4])
        for i in range(5):
            for key in ("a", "b", "scan"):
                bad = copy.deepcopy(meta)
                item = bad["resolutions"][i]
                item[key] = item["b"] if key != "b" else item["a"]
                with self.subTest(field=item["field"], key=key), self.assertRaises(ValueError):
                    cr.reconcile(bad, raw, differences)
        with self.assertRaisesRegex(ValueError, "unaccounted"):
            cr.reconcile(dict(meta, resolutions=meta["resolutions"][:-1]), raw, differences)
        bad = copy.deepcopy(meta)
        bad["charts"]["15.79"]["group_spans"] = [[2, 15], [16, 19]]
        with self.assertRaisesRegex(ValueError, "spans"):
            cr.reconcile(bad, raw, differences)
        raw["b"]["15.79"]["rows"][22][1] = ""
        with self.assertRaisesRegex(ValueError, "stale"):
            cr.reconcile(meta, raw, differences)
        with self.assertRaisesRegex(ValueError, "unexpected"):
            cr.reconcile(meta, raw, cr.compare(meta["charts"], **raw))

    def test_close_assault_loss_intervals(self):
        chart = cr.report(*self.p99, "15.79")
        pairs = [a + b for a in "123456" for b in "123456"]
        counts = []
        exceptions = {}
        invalid = []
        for side, first in (("attacker", 1), ("defender", 13)):
            for col, band in enumerate(chart["columns"][1:-1], 2):
                hits = {pair: [] for pair in pairs}
                for i in range(first, first + 9):
                    row = chart["rows"][i-1]
                    cell = row[col-1]
                    if cell == "-":
                        continue
                    ends = cell.split("-")
                    if any(end not in pairs for end in ends):
                        invalid.append((i, col, cell))
                    for pair in pairs:
                        if ends[0] <= pair <= ends[-1]:
                            hits[pair].append(row[0])
                for pair, labels in hits.items():
                    counts.append(len(labels))
                    if len(labels) != 1:
                        exceptions[side, band, pair] = labels
        gap = ["34", "35", "36"]
        overlap = ["24", "25", "26", "31", "32", "33"]
        self.assertEqual(exceptions, {("defender", "+2", p): [] for p in gap} |
                         {("defender", "+4", p): ["15%", "10%"] for p in overlap})
        self.assertEqual((len(counts), counts.count(1)), (1296, 1287))
        self.assertEqual(invalid, [(5, 7, "13-18")])
        anomaly, missing, double = chart["loss_coverage"]["exceptions"]
        self.assertEqual((anomaly["field"], anomaly["printed"]), ("rows/5/7", "13-18"))
        self.assertEqual((missing["gap"], missing["printed"]), (gap, ["24-33", "41-52"]))
        self.assertEqual((double["overlap"], double["printed"]), (overlap, ["21-33", "24-45"]))

    def test_close_assault_sum_intersections(self):
        def sums(cell):
            values = set()
            if cell not in ("", "-"):
                for part in cell.split(","):
                    ends = list(map(int, part.split("-")))
                    self.assertTrue(2 <= ends[0] <= ends[-1] <= 12)
                    values.update(range(ends[0], ends[-1] + 1))
            return values

        chart = cr.report(*self.p99, "15.79")
        intersections = {}
        for j, band in enumerate(chart["columns"][1:-1], 1):
            capt, eng, defender, one, two, three = (
                sums(chart["rows"][i-1][j]) for i in (10, 11, 22, 23, 24, 25))
            self.assertFalse(capt & eng)
            self.assertFalse((one & two) | (one & three) | (two & three))
            if defender & one:
                intersections[band] = defender & one
        recorded = chart["sum_coverage"]["defender_capture_and_one_hex"]
        self.assertEqual(intersections, {band: sums(cell) for band, cell in recorded.items()})

    def test_morale_strafing_and_weather_intervals(self):
        pairs = [a + b for a in "123456" for b in "123456"]

        def covered(cells):
            values = []
            for cell in cells:
                if cell != "-":
                    ends = cell.split("...")
                    self.assertIn(len(ends), (1, 2))
                    values.extend(pairs[pairs.index(ends[0]):pairs.index(ends[-1]) + 1])
            return values

        morale = cr.report(*self.p100, "17.4")
        self.assertEqual(morale["group_spans"], [[2, 11]])
        self.assertEqual(morale["columns"][1:], ["+4", "+3", "+2", "+1", "NO", "-1", "-2", "-3", "-4", "SURR"])
        self.assertEqual([row[0] for row in morale["rows"]],
                         ["+8+", *[f"+{i}" for i in range(7, 0, -1)],
                          *map(str, range(0, -17, -1)), "-17-"])
        self.assertEqual(sum(row.count("-") for row in morale["rows"]), 164)
        for row in morale["rows"]:
            expected = [p for p in pairs if not (row[0] == "-4" and p == "56")]
            self.assertEqual(covered(row[1:]), expected, row[0])
        gap, = morale["coverage"]["exceptions"]
        self.assertEqual(gap["gap"], ["56"])
        self.assertEqual(morale["rows"][12][7:9], gap["printed"])
        self.assertIn("17.26", morale["notes"][0])

        strafing = cr.report(*self.p100, "40.8")
        self.assertEqual(strafing["group_spans"], [[1, 10]])
        self.assertEqual(strafing["columns"][-2:], ["46+", "Result"])
        self.assertEqual([r[-1] for r in strafing["rows"]], list("0123"))
        self.assertEqual(sum(row.count("-") for row in strafing["rows"]), 12)
        for column in list(zip(*strafing["rows"]))[:10]:
            self.assertEqual(covered(column), pairs)
        self.assertEqual(cr.report(*self.p100, "40.8", 2, 1)["value"], "64...66")
        self.assertEqual(cr.report(*self.p100, "40.8", 4, 11)["heading"], "Result")
        self.assertIn("two columns left", strafing["notes"][0])
        self.assertIn("minimum number of Armor Protection Points", strafing["notes"][1])

        weather = cr.report(*self.p101, "29.61", 2, 4)
        self.assertEqual((weather["heading"], weather["lookup_heading"], weather["group_heading"]),
                         (None, "Game-Turn 3", "Game-Turn"))
        self.assertEqual(weather["value"], "109...110")
        self.assertEqual(weather["header_markers"], {"*": [7, 8]})
        self.assertIn("Table 29.62", weather["notes"][0])
        rows = self.p101[1]["29.61"]["rows"]
        turns = []
        for row in rows:
            self.assertEqual(covered(row[4:]), pairs)
            for span in row[1:4]:
                if span != "-":
                    first, last = map(int, span.split("..."))
                    turns.extend(range(first, last + 1))
        self.assertEqual(sorted(turns), list(range(1, 111)))
        self.assertEqual(sum(row.count("-") for row in rows), 5)

    def test_training_and_inline_labels(self):
        training = cr.report(*self.p100, "17.6")
        self.assertEqual(training["columns"], ["Type of Replacement Point", "Number of OpStages"])
        self.assertEqual([r[1] for r in training["rows"]], ["3", "6", "1", "12", "6"])
        self.assertIn("uncrating", training["notes"][0])
        wells = cr.report(*self.p100, "52.8", 4, 3)
        self.assertIsNone(wells["heading"])
        self.assertEqual(wells["lookup_heading"], "Result")
        self.assertEqual(wells["values"], ["Sweeten (Unpoison) Well", "4...6",
                                           "No effect (well still poisoned)."])
        self.assertEqual([r[1] for r in self.p100[1]["52.8"]["rows"]],
                         ["1", "2...6", "1...3", "4...6"])

    def test_section_headers_and_printed_spellings(self):
        for row, nation in ((1, "Allied"), (10, "Allied"), (11, "German"), (17, "German"),
                            (18, "Italian"), (23, "Italian")):
            result = cr.report(*self.p101, "19.5", row, 1)
            self.assertEqual(result["heading"], nation + " Unit Type")
            self.assertEqual(result["lookup_heading"], "Unit Type")
        attach = cr.report(*self.p101, "19.5")
        self.assertEqual(attach["rows"][1][0], "Armor Division (GT-1-67)")
        self.assertEqual(attach["rows"][4][0], "Tank Brigade (GT 1-67)")
        self.assertIn("Machinegune", attach["notes"][0])
        self.assertEqual(attach["uncertainties"], [])
        raw = [d for d in attach["reader_differences"] if d["field"].startswith("uncertainties/")]
        self.assertEqual(len(raw), 2)
        self.assertIn("Machinegune", raw[1]["b"])
        missions = cr.report(*self.p101, "39.5")
        self.assertEqual(missions["section_rows"], [1, 13])
        self.assertEqual(missions["rows"][1], ["Commonweath"])
        self.assertEqual(missions["rows"][18], ["Flak Suppresiion"])
        self.assertEqual(missions["rows"][21:23], [["Ports†"], ["Tanks‡"]])
        self.assertEqual(missions["markers"]["*"], [[15, 1], [16, 1], [28, 1], [32, 1], [33, 1]])
        self.assertTrue(missions["notes"][2].endswith("Hurricane IID’s."))
        self.assertTrue(missions["notes"][3].endswith("Charts 4.6)"))
        self.assertIsNone(cr.report(*self.p101, "39.5", 19, 1)["heading"])

    def test_replacement_key_and_repair_exceptions(self):
        chart = cr.report(*self.p102, "20.3")
        self.assertEqual(chart["header_connector"], {"text": "Requires", "between": [1, 2]})
        self.assertEqual(chart["notes"][0], "Key:")
        self.assertEqual([d["field"] for d in chart["reader_differences"]],
                         [f"notes/{i}" for i in range(1, 11)])
        for i, (mark, row) in enumerate(zip("ᵃᵇᶜᵈᵉᶠᵍ", (2, 3, 5, 6, 8, 10, 18)), 1):
            self.assertEqual(chart["markers"][mark], [[row, 1]])
            self.assertTrue(chart["rows"][row-1][0].endswith(mark))
            self.assertTrue(chart["notes"][i].startswith(chart["marker_notes"][mark]))
        self.assertIn("its ratings.", chart["notes"][-1])
        self.assertIn("Autobelinda 41’s", chart["notes"][-1])
        self.assertEqual(chart["rows"][9][1], "none")
        self.assertIn("sixth Operations Stage", chart["notes"][6])
        self.assertEqual(chart["rows"][-1], ["Squadron Ground Support Unit", "1 Inf & Supplies"])
        self.assertEqual(chart["correction"], "sep1979-047")
        # Removing the f key must fail even though the abbreviation Inf ends in f.
        bad = copy.deepcopy(chart)
        bad["notes"][6] = "Missing label"
        with self.assertRaisesRegex(ValueError, "note marker"):
            cr.check_notes(bad, chart)
        repair = cr.report(*self.p102, "22.15")
        self.assertEqual(repair["markers"], {"*": [[4, 3]]})
        self.assertEqual(repair["rows"][0][-1], "None")
        self.assertEqual(repair["rows"][3:], [["Field", "De", "Tank*", "2 Stores and 2 Fuel"],
                                              ["Facility", "De", "Tank", "2 Stores and 2 Fuel"]])
        self.assertIn("Squadron. Only German", repair["notes"][0])
        self.assertIn("Squadron; Only German", repair["reader_differences"][0]["b"])
        self.assertIn("repair may not be performed", repair["notes"][0])

    def test_breakdown_all_bands(self):
        chart = cr.report(*self.p102, "21.38")
        self.assertEqual(chart["group_spans"], [[1, 9]])
        self.assertEqual(chart["columns"][-2:], ["71+", "% Breakdown"])
        self.assertEqual([r[-1] for r in chart["rows"]], ["0", "10", "25", "33", "50", "75"])
        self.assertNotIn("group_heading", cr.report(*self.p102, "21.38", 1, 10))
        self.assertEqual(chart["rule_conflict"]["status"], "unresolved")
        dashes = [[i, j] for i, row in enumerate(chart["rows"], 1)
                  for j, value in enumerate(row, 1) if value == "-"]
        self.assertEqual(dashes, chart["coverage"]["dash_positions"])
        pairs = [a + b for a in "123456" for b in "123456"]
        for column in list(zip(*chart["rows"]))[:9]:
            covered = []
            for cell in column:
                if cell != "-":
                    ends = cell.split("...")
                    covered.extend(pairs[pairs.index(ends[0]):pairs.index(ends[-1]) + 1])
            self.assertEqual(covered, pairs)

    def test_repair_groups_and_weather_exceptions(self):
        tanks = cr.report(*self.p103, "22.44")
        self.assertEqual(tanks["group_spans"], [[3, 5], [6, 6]])
        self.assertEqual(tanks["rows"][-1], ["6,7", "-", "J", "J", "J", "J"])
        self.assertNotIn("group_heading", cr.report(*self.p103, "22.44", 1, 2))
        self.assertIn("Mobile Tank Recovery Squadron", tanks["notes"][1])
        repair = cr.report(*self.p103, "22.8")
        self.assertEqual(repair["group_spans"], [[2, 4], [5, 6]])
        self.assertIn("Tank Destroyer. 1 = One Light", repair["notes"][0])
        self.assertEqual(repair["correction"], "sep1979-054")
        self.assertEqual(repair["rows"][4][1:4], ["0", "0", "0%"])
        self.assertEqual(repair["rows"][-1], ["8", "na", "na", "na", "10%*", "10%"])
        self.assertEqual(len(repair["markers"]["*"]), 7)
        weather = cr.report(*self.p103, "29.7", 1, 4)
        self.assertEqual((weather["heading"], weather["value"]), ("3", "D,E*"))
        self.assertEqual(weather["values"][-1], "B,C,D")
        self.assertIn("(Nile) Delta", weather["notes"][0])

    def test_raid_targets_and_note_only_blocks(self):
        chart = cr.report(*self.p103, "27.91")
        self.assertEqual(chart["columns"], [])
        self.assertEqual(chart["lookup_columns"], ["Target", "Die", "Result"])
        self.assertEqual(chart["note_markers"]["*"], ["notes/2", "notes/3", "notes/8"])
        self.assertIn("10 CP’s", chart["notes"][-1])
        self.assertEqual([i for i, row in enumerate(chart["rows"], 1) if row[1:] == ["", ""]], [8, 9])
        for i, (first, last) in enumerate(chart["target_rows"]):
            rows = chart["rows"][first-1:last]
            self.assertTrue(all(chart["notes"][i].startswith(row[0] + ":") for row in rows))
            if first in (8, 9):
                continue
            covered = []
            for _, die, result in rows:
                self.assertTrue(result)
                if "..." in die:
                    lo, hi = map(int, die.split("..."))
                    covered.extend(range(lo, hi + 1))
                else:
                    covered.extend(map(int, die.split(",")))
            self.assertEqual(covered, list(range(1, 7)))

    def test_construction_and_demolition_positions(self):
        chart = cr.report(*self.p104, "24.17")
        self.assertEqual(chart["header_markers"], {"*": [4], "†": [6]})
        self.assertEqual(chart["markers"]["‡"], [[i, 2] for i in (1, 8, 11, 14, 16)])
        self.assertTrue(chart["notes"][1].startswith("Notes: † ="))
        self.assertIn("Salt Barsh", chart["rows"][0][5])
        self.assertIn("Salt Marsh", chart["rows"][1][5])
        self.assertEqual([c["printed_row"] for c in chart["shared_cells"]], [12, 14])
        for entry in chart["shared_cells"]:
            for i in entry["rows"]:
                for j in entry["columns"]:
                    self.assertEqual(bool(chart["rows"][i-1][j-1]), i == entry["printed_row"])
        self.assertEqual(chart["rows"][15][3].splitlines(),
                         ["a) Tobruk 50 Ammo + 25 Stores", "b) Other 25 Ammo + 10 Stores"])
        self.assertEqual([r[4] for r in chart["rows"][-2:]], ["3 CP’s", "2 CP’s"])
        self.assertEqual([c["case"] for c in chart["rule_conflicts"] if c["status"] == "unresolved"],
                         ["24.72", "24.73", "24.76", "24.83", "24.84", "24.9"])
        demo = cr.report(*self.p105, "24.18")
        self.assertEqual([(i, j) for i, row in enumerate(demo["rows"], 1)
                          for j, cell in enumerate(row, 1) if not cell], [(1, 4), (3, 5), (8, 4)])
        self.assertEqual(demo["rows"][4][2:4], ["Not allowed", "1"])
        self.assertEqual([r[3] for r in demo["rows"][-2:]], ["upon entry", "% of CP’s"])
        self.assertIn("HQ E = Headquarters", demo["notes"][3])

    def test_refit_panels_capacity_and_recovery(self):
        capacity = cr.report(*self.p105, "35.23")
        for _, ready, reserve, total in capacity["rows"]:
            self.assertEqual(int(ready) + int(reserve), int(total))
        plane, squadron = [cr.report(*self.p105, "38.37 " + part) for part in "AB"]
        self.assertEqual(plane["printed_case"], squadron["printed_case"])
        self.assertEqual(plane["columns"], ["", "Commonwealth", "German", "Italian"])
        self.assertEqual(plane["rows"], [["Dice Roll to Refit", "2...8", "2...7", "2...6"]])
        self.assertEqual(squadron["columns"], ["Dice Roll:", *"12345", "6,7", "8,9"])
        self.assertEqual(squadron["rows"][0][1:], "100 80 70 60 50 40 33".split())
        self.assertEqual(squadron["capture_paths"]["a"]["row"], "rows/2/1-8")
        self.assertIn("Add two", plane["notes"][0])
        self.assertIn("Italian Ground Support Unit add 2", squadron["notes"][0])
        recovery = cr.report(*self.p105, "45.6", 2, 4)
        self.assertEqual((recovery["heading"], recovery["value"]), ("3...6", "L&K"))
        for note, literal in zip(recovery["notes"][1:], ("comabt", "permenently", "performedon")):
            self.assertIn(literal, note)

    def test_refit_rejects_hidden_or_changed_values(self):
        meta, _ = self.p105
        folder = cr.ROOT / "data/chart-readings/p105"
        for row, column, value in ((0, 4, "0"), (0, 1, "2…9"), (1, 7, "34")):
            raw = {r: json.loads((folder / f"{r}.json").read_bytes())["charts"] for r in "ab"}
            raw["a"]["38.37"]["rows"][row][column] = value
            with self.subTest(row=row, column=column), self.assertRaises(ValueError):
                cr.reconcile(meta, raw, cr.compare(meta["charts"], **raw))

    def test_fuel_chart_exact_positions(self):
        fuel = cr.report(*self.p106, "49.19")
        self.assertEqual(fuel["columns"], ["CP’s Expended in Movement", *"1234567"])
        self.assertEqual(fuel["group_spans"], [[2, 8]])
        self.assertEqual([r[0] for r in fuel["rows"]],
                         "1 2 3 4 5 10 15 20 25 30 35 40 45 50".split())
        self.assertEqual(fuel["rule_conflict"]["case"], "49.13")
        self.assertEqual(fuel["rule_conflict"]["status"], "unresolved")
        whole = partial = 0
        for i, row in enumerate(fuel["rows"], 1):
            cp = int(row[0])
            self.assertNotIn("group_heading", cr.report(*self.p106, "49.19", i, 1))
            for rate in range(1, 8):
                cell = cr.report(*self.p106, "49.19", i, rate + 1)
                self.assertEqual(cell["group_heading"], "Vehicle’s Fuel Consumption Rate")
                self.assertEqual(cell["heading"], str(rate))
                self.assertRegex(cell["value"], r"^[0-9]+[.][0-9]$" if cp < 5 else r"^[0-9]+$")
                amount = Fraction(cell["value"])
                self.assertEqual(amount, Fraction(cp * rate, 5))
                if cp % 5:
                    partial += 1
                    self.assertLess(amount, rate)
                else:
                    whole += 1
                    self.assertEqual(amount, (cp // 5) * rate)
        self.assertEqual((whole, partial), (70, 28))
        self.assertEqual(fuel["coverage"]["positions"], whole + partial)

    def test_air_panels_and_spelling(self):
        for case, values in (("40.4", "Scramble 6 5 4 3 2 1"),
                             ("42.27", "Reveal: 0 1 2 3 4 5 6 7 8 All"),
                             ("45.4", "Adjustment: 0 1 2 3 4 5"),
                             ("45.5", "Kill: na 11 12 13 14 15 16 22 24 26 32 34 36 43 46 53 56")):
            self.assertEqual(cr.report(*self.p106, case, 1)["values"], values.split())
        self.assertEqual(cr.report(*self.p106, "41.39", 1)["values"], ["Harbor Mined:", *"0123456"])
        flak = cr.report(*self.p106, "46.4")
        self.assertEqual(flak["correction"], "sep1979-095")
        self.assertEqual(flak["rows"], [["1 to 23", "0"], ["24 to 47", "1"],
                                        ["48 to 71", "2"], ["72 or more", "3"]])
        kill = cr.report(*self.p106, "45.5", 1, 3)
        self.assertEqual((kill["group_heading"], kill["heading"]), ("Adj TacAir Diff:", "-5...-12"))
        self.assertEqual(kill["columns"][:5], ["", "-13 or less", "-5...-12", "-2...-4", "-1"])
        self.assertEqual(kill["columns"][-1], "+12 or more")
        self.assertEqual(kill["group_spans"], [[2, 18]])
        for item in self.p106[0]["resolutions"]:
            self.assertIn("manuever", item["scan"].lower())
            self.assertIn("maneuver", item["b"].lower())
        for first, second in ((" ", "-13 or less"), ("", ""), ("Kill:", "-13 or less")):
            bad = copy.deepcopy(self.p106[1]["45.5"])
            bad["columns"][:2] = [first, second]
            with self.assertRaisesRegex(ValueError, "invalid columns"):
                list(cr.fields(bad, kill))

    def test_water_and_dump_amendments(self):
        water = cr.report(*self.p109, "52.7")
        self.assertEqual(water["rows"][0], ["Town:", "100", "150", "200", "300", "350*", "500*"])
        self.assertEqual(water["rows"][1], ["Bir:", "50", "100", "150", "200*", "300*", "400*"])
        self.assertEqual(water["correction"], "sep1979-102")
        supply = cr.report(*self.p109, "54.12")
        self.assertEqual(supply["rule_conflict"]["case"], "54.13")
        self.assertEqual(sum(r.count("U") for r in supply["rows"]), 8)
        self.assertEqual(supply["rows"][-1], ["Non-Dump", "50", "0", "50", "0"])
        dump = cr.report(*self.p109, "54.17")
        self.assertIn("1/3 or the unit’s Basic CPA", dump["notes"][2])
        self.assertEqual(dump["uncertainties"], [])
        self.assertEqual(dump["rule_conflict"]["status"], "unresolved")
        self.assertEqual(dump["correction"], "sep1979-103")
        self.assertEqual([entry["amended"] for entry in dump["amended_cells"]], ["0", "100"])
        for change, column in zip(dump["amended_cells"], (3, 11)):
            cell = cr.report(*self.p109, "54.17", 1, column)
            self.assertEqual((cell["heading"], cell["value"]), (change["heading"], "33"))

    def test_truck_capacity_heading_levels(self):
        chart = cr.report(*self.p109, "54.2")
        self.assertEqual(chart["markers"], {"†": [[1, 5]], "‡": [[1, 14]]})
        self.assertEqual(chart["header_markers"], {"*": [4]})
        self.assertIn("18 BP’s", chart["notes"][3])
        self.assertEqual(chart["rule_conflict"]["status"], "unresolved")
        for col in range(1, 15):
            cell = cr.report(*self.p109, "54.2", 1, col)
            if 5 <= col <= 11:
                inner = "TOE Strength Points" if col <= 7 else "Supply Points"
                self.assertEqual(cell["group_headings"], ["MAXIMUM TRANSPORT CAPACITY", inner])
                self.assertEqual(cell["group_heading"], inner)
            elif 2 <= col <= 4:
                self.assertEqual(cell["group_heading"], "CPA")
            else:
                self.assertNotIn("group_heading", cell)
        for reader, key in (("a", "span"), ("b", "columns")):
            path = cr.ROOT / "data/chart-readings/p109" / f"{reader}.json"
            raw = json.loads(path.read_bytes())["charts"]["54.2"]
            raw["groups"][3][key].reverse()
            with self.assertRaisesRegex(ValueError, "columns differ"):
                list(cr.fields(raw, chart))
        chart = copy.deepcopy(chart)
        chart["group_spans"][2] = [5, 8]
        with self.assertRaisesRegex(ValueError, "truck group spans"):
            list(cr.fields(raw, chart))

    def test_shipping_equivalents_and_port_limits(self):
        chart = cr.report(*self.p110, "54.5")
        self.assertEqual(chart["columns"], [])
        self.assertEqual(chart["lookup_columns"], ["Item or transport", "Equivalent"])
        for row, left in ((1, "One Point Of"), (7, "One Replacement Point By"),
                          (10, "Truck/Motorization Point by"), (12, "Railroad/Interport")):
            cell = cr.report(*self.p110, "54.5", row, 1)
            self.assertEqual((cell["heading"], cell["lookup_heading"]), (left, "Item or transport"))
            self.assertEqual(cell["columns"][1], "Equivalent Tonnage" if row < 12
                             else "Stacking Point Equivalent")
        self.assertEqual([r[1] for r in chart["rows"][:4]], ["4", "1/8", "1", "1/6"])
        self.assertEqual([r[1] for r in chart["rows"][8:11]], ["n/a (see below)", "50†", "P"])
        self.assertEqual(chart["rows"][11], ["Truck/Motorization Point‡", "1/10"])
        ports = cr.report(*self.p110, "55.3")
        self.assertEqual(ports["columns"][2:4], ["Stacking Points In", "Stacking Points Out"])
        self.assertEqual(ports["rows"][3], ["Tobruk†", "5", "1", "3", "1,700"])
        self.assertEqual([r[2] for r in ports["rows"][-4:]], ["0‡", "0‡", "na", "na"])
        self.assertEqual([s[:2] for s in ports["notes"][3:]], ["*M", "†B", "‡A"])
        self.assertEqual(ports["rule_conflict"]["status"], "unresolved")
        self.assertIn("1,530", ports["amendments"]["sep1979-067"])

    def test_commonwealth_unit_groups_and_assignments(self):
        chart = cr.report(*self.p133, "4.46a")
        rows = chart["rows"]
        self.assertEqual([r[1] for r in rows], [*"abcdefghjklmnpqrstuvwxyz", "aa", "bb"])
        self.assertEqual([r[0] for r in rows if r[0]], [g["label"] for g in chart["groups"]])
        self.assertEqual(chart["assignment_rows"], [2, 3, 4, 7, 22, 23, 24, 25, 26])
        self.assertEqual([i for i, r in enumerate(rows, 1) if r[3].startswith("–\nmay assign ")],
                         chart["assignment_rows"])
        self.assertEqual([r[9] for r in rows if "\n" in r[9]],
                         ["–\n" + n for n in ("(1)", "3", "(1)", "10†", "6", "4", "11", "8", "6")])
        self.assertEqual([(r[1], r[8]) for r in rows if r[8] == "1/1" and r[2] == "10"],
                         [("q", "1/1"), ("t", "1/1")])
        self.assertIn("‘k’ thru ‘t’ inclusive", chart["notes"][5])
        self.assertEqual(chart["rule_conflict"]["id"], "chart-4-46a/anti-tank-eligibility")
        self.assertIn("‘n’, ‘p’, ‘r’ and ‘s’", chart["notes"][6])
        self.assertIn("Commonwealth LDG", chart["notes"][7])
        with self.assertRaisesRegex(ValueError, "row out of range"):
            cr.report(*self.p133, "4.46a", 27)
        with self.assertRaisesRegex(ValueError, "unknown chart"):
            cr.load(134, case="4.46a", verify_source=False)

    def test_c3721_unit_codes(self):
        # §60.41 and OA pp. 116–117, 122. N uses the maximum. Six guns are listed explicitly.
        rnf = cr.report(*self.p133, "4.46a", 19, 10)
        self.assertEqual(rnf["row_group_heading"], "Infantry Bn-Eq")
        self.assertEqual(rnf["values"], ["", "u", "8", *["–"] * 5, "4/6", "3"])
        rha = cr.report(*self.p133, "4.46a", 25, 10)
        self.assertEqual(rha["row_group_heading"], "Anti-tank Battalion-Eq Equivalents")
        self.assertEqual(rha["values"][1:4],
                         ["aa", "15", "–\nmay assign up to eight anti-tank TOE Strength Points"])
        self.assertEqual((rha["heading"], rha["value"]), ("Maximum TOE", "–\n8"))
        self.assertEqual(cr.report(*self.p138, "4.47", 27)["values"][:2], ["2-pounder", "15"])

    def test_commonwealth_key_source(self):
        meta, _ = self.p133
        chart = cr.report(*self.p133, "4.46a")
        self.assertTrue(chart["source_verified"])
        self.assertEqual(chart["source"]["clip"], [75, 134, 564, 649])
        self.assertEqual(chart["source"]["key_source"], {
            "page": 134, "clip": [71, 480, 552, 646],
            "crop_sha256": "55b803fee6c81d29274133c307b1960e78ac600af0658bf836ad63107fe9a9ec",
        })
        self.assertTrue(chart["notes"][0].startswith("Key: CPA = Capability Point Alowance."))
        self.assertIn("Point Allowance.", chart["resolutions"][0]["a"])
        bad = copy.deepcopy(meta)
        bad["key_source"]["crop_sha256"] = meta["crop_sha256"]
        with self.assertRaisesRegex(ValueError, "crop digest mismatch on page 134"):
            cr.verify_crop(cr.ROOT / chart["source"]["pdf"], 133, bad)

    def test_commonwealth_weapon_groups(self):
        for first, last, name in ((1, 14, "Tank Weapon Systems"), (15, 26, "Artillery"),
                                  (27, 30, "Anti-tank"), (31, 32, "Anti-air")):
            for row in range(first, last + 1):
                cell = cr.report(*self.p138, "4.47", row, 8)
                self.assertEqual((cell["row_group_heading"], cell["heading"]),
                                 (name, "Close Assasult Off/Def"))
                self.assertNotIn("group_heading", cell)
        chart = cr.report(*self.p138, "4.47")
        self.assertEqual(chart["rows"][0][6], "1")
        self.assertEqual(chart["rows"][13][7:], ["0/(2)", "3", "1L"])
        self.assertEqual(chart["rows"][14][-1], "–")
        self.assertEqual(chart["rows"][25][-1], "0")
        self.assertIn("Close Assault Off/Def", chart["notes"][0])
        self.assertTrue(chart["notes"][1].startswith("*US tank."))
        self.assertEqual(chart["header_markers"], {"*": [10]})
        self.assertEqual(chart["markers"]["*"], [[8, 1], [11, 1], [12, 1]])
        self.assertIn("addendum-23-15", chart["amendments"])
        bad = copy.deepcopy(self.p138[1]["4.47"])
        bad["groups"][1]["first_row"] = 14
        with self.assertRaisesRegex(ValueError, "row group span"):
            list(cr.fields(bad, chart))

    def test_pescatori_organization_and_attachment(self):
        case = "4.44b Pescatori"
        chart = cr.report(*self.p148, case)
        self.assertEqual(chart["printed_case"], "4.44b")
        self.assertEqual(chart["source"]["clip"], [65, 533, 556, 782])
        self.assertEqual(chart["columns"], ["Notes", "Unit", "Counter Abbreviation",
                                            "ID Code", "TOE & Weapon System(s)", "Arrives"])
        rows = chart["rows"]
        self.assertEqual([r[3] for r in rows], ["b", "h", "x", "x", "x", "h", "x", "x", "x", "jj", ""])
        self.assertEqual([r[5] for r in rows], ["D"] * 11)
        self.assertEqual([len(r[1]) - len(r[1].lstrip()) for r in rows],
                         [0, 1, 2, 2, 2, 1, 2, 2, 2, 1, 1])
        self.assertEqual(rows[0][1:3], ["2nd Libyan Infantry HQᴱ", "2 Libyan"])
        self.assertEqual(rows[2][2:], ["II/3L", "x", "N", "D"])
        self.assertEqual([r[4] for r in rows if r[3] in ("b", "x")], ["N"] * 7)
        self.assertEqual((rows[1][4], rows[5][4]), ("1 × 65/17", "1 × 65/17 Gun"))
        self.assertEqual(rows[9][2:5], ["2 Libyan", "jj", "9 × 75/27 Gun, 3 × 100/17 Howitzer"])
        self.assertEqual(rows[10], ["a", " IX(L) Tank Bn", "IX(L)", "", "", "D"])
        self.assertEqual(chart["notes"][0], "Basic Morale: −2")
        self.assertIn("a = IX(L) is officially part of the Libyan Tank Command.", chart["notes"][1])
        self.assertIn("attached to the 2nd Libyan.", chart["notes"][1])
        self.assertEqual(cr.report(*self.p148, case, 11, 4)["value"], "")
        self.assertEqual(chart["uncertainties"], [])
        self.assertEqual({d["field"] for d in chart["reader_differences"]},
                         {"rows/2/5", "rows/6/5", "rows/10/5", "uncertainties/1", "uncertainties/2"})

    def test_pescatori_preserves_printed_key_and_rejects_shared_ocr_error(self):
        meta, _ = self.p148
        folder = (cr.ROOT / meta["assessment"]).parent
        raw = {r: json.loads((folder / f"{r}.json").read_bytes())["charts"] for r in "ab"}
        with self.assertRaisesRegex(ValueError, "printed chart identifier"):
            cr.compare(meta["charts"], {"4.44b Pescatori": raw["a"]["4.44b"]}, raw["b"])
        for capture in raw.values():
            capture["4.44b"]["rows"][9][3] = "ij"
        with self.assertRaisesRegex(ValueError, "changed reading"):
            cr.reconcile(meta, raw, meta["reader_differences"])

    def test_italian_weapon_ratings_and_blank(self):
        cell = cr.report(*self.p172, "4.48", 1, 6)
        self.assertEqual((cell["heading"], cell["value"], cell["row_group_heading"]),
                         ("Vul", "", "Tank Weapon Systems"))
        self.assertEqual(cell["values"][4:7], ["0", "", "1"])
        self.assertEqual(cr.report(*self.p172, "4.48", 2, 6)["value"], "–")
        chart = cr.report(*self.p172, "4.48")
        self.assertEqual(chart["columns"][7], "Close Assasult Off/Def")
        self.assertIn("proved to the one", chart["notes"][1])
        self.assertEqual(chart["rows"][3][-2:], ["2", "1R"])
        self.assertIn("sep1979-052", chart["amendments"])
        self.assertEqual(chart["rule_conflict"]["status"], "unresolved")
        self.assertEqual([chart["rows"][i][1] for i in (17, 19)], ["0+", "0+"])
        self.assertEqual(chart["markers"], {"*": [[8, 1]], "**": [[9, 5]],
                                            "***": [[13, 1]], "****": [[18, 1]]})
        bad = copy.deepcopy(chart)
        bad["rows"][8][4] = "2*"
        with self.assertRaisesRegex(ValueError, "marker locations"):
            cr.check_notes(bad, chart)

    def test_german_print_and_september_alignment(self):
        chart = cr.report(*self.p173, "4.49")
        self.assertEqual(chart["header_markers"], {"*": [10]})
        self.assertNotIn("*", chart["markers"])
        self.assertIn("1R until thee beginning of the 1/31", chart["notes"][1])
        self.assertEqual(chart["row_group_spans"], [[1, 20], [21, 26], [27, 28]])
        pak = cr.report(*self.p173, "4.49", 23, 8)
        self.assertEqual((pak["row_group_heading"], pak["heading"], pak["value"]),
                         ("Anti-Tank (Gun) Weapon Systems", "Close Assault Off/Def", "1½1"))
        self.assertEqual(pak["rule_conflict"]["path"], "rows/23/8")
        self.assertEqual(pak["rule_conflict"]["status"], "unresolved")
        self.assertEqual(chart["rows"][2][5:], ["3", "4/4", "3", "4/4", "3"])
        self.assertIn("sep1979-018", chart["amendments"])
        for item, row, expected in zip(chart["amended_rows"], (3, 24, 26), (
                ["25", "1", "–", "4", "–", "3", "4/4", "3", "0"],
                ["15", "–", "–", "9", "2", "–", "1/1", "1", "–"],
                ["25", "–", "–", "9", "2", "2", "3/2", "2", "0"]), strict=True):
            self.assertEqual(item["path"], f"rows/{row}")
            self.assertEqual(item["printed"], chart["rows"][row - 1])
            self.assertEqual(item["amended"], [item["printed"][0], *expected])
            if row != 3:
                self.assertEqual(item["printed"][1:], [*expected[1:], ""])
                self.assertIn("inferred", item["basis"])

    def test_supply_and_convoy_panels(self):
        for packet, case, group, headings in (
            (self.p142, "32.47", "Supply Period", ["I", "II", "III"]),
            (self.p177, "32.46", "Tonnage Availability Letter", list("ABCDEFG")),
            (self.p179, "56.4", "Month", "Jan Feb Mar Apr May June July Aug Sept Oct Nov Dec".split()),
        ):
            self.assertTrue(cr.report(*packet)["source_verified"])
            self.assertNotIn("group_heading", cr.report(*packet, case, 1, 1))
            for col, name in enumerate(headings, 2):
                cell = cr.report(*packet, case, 1, col)
                self.assertEqual((cell["group_heading"], cell["heading"]), (group, name))
        commonwealth = cr.report(*self.p142, "32.47", 6, 4)
        self.assertEqual(commonwealth["value"], "7")
        diff = commonwealth["reader_differences"]
        self.assertEqual([d["a"] for d in diff], commonwealth["notes"])
        self.assertEqual([d["b"] for d in diff], [" ".join(commonwealth["notes"]), None])
        axis = cr.report(*self.p177, "32.46", 1, 2)
        self.assertEqual(axis["values"][1:3], ["0", "0"])
        self.assertEqual(axis["notes"], ["#Supply Units Available for that Game-Turn."])
        self.assertEqual(axis["reader_differences"][0]["b"], "# Supply Units Available for that Game-Turn.")
        convoy = cr.report(*self.p179, "56.4")
        self.assertEqual(convoy["rows"][0], ["1940"] + ["-"] * 8 + ["B"] * 4)
        self.assertEqual(convoy["rows"][2][-1], "C")
        for page, others in ((142, ("30.6", "34.86", "42.53")), (177, ("30.46", "32.66", "34.85")),
                             (179, ("4.47",))):
            with self.assertRaisesRegex(ValueError, "unknown chart"):
                cr.load(page, panel="full")
            for case in others:
                with self.assertRaisesRegex(ValueError, "unknown chart"):
                    cr.load(page, case=case)

    def test_convoy_capacity_panel(self):
        self.assertEqual(self.p179[0]["panel"], "convoy")
        table = cr.report(*self.capacity, "56.5")
        self.assertTrue(table["source_verified"])
        self.assertEqual(table["assessment"], "data/chart-readings/p179/capacity-assessment.json")
        self.assertEqual(table["title"], "[56.5] AXIS NAVAL CONVOY CAPACITY TABLE")
        headings = ["Axis Convoy Level", "Fixed Tonnage", "+", "Variable Tonnage"]
        self.assertEqual(table["columns"], headings)
        note = ("Axis Convoy Capacity is equal to the sum of the Fixed Tonnage plus the Variable "
                "Tonnage multiplied by the die roll. Round fractions upwards to the nearest 1,000 tons.")
        fixed = ["6,000", "7,000", "10,000", "11,000", "11,000", "15,000", "32,000"]
        variable = ["1,000", "1,500", "1,500", "2,000", "2,500", "2,000", "3,000"]
        for row, level in enumerate("ABCDEFG", 1):
            values = [level, fixed[row - 1], "", variable[row - 1] + " × Die Roll"]
            for col, value in enumerate(values, 1):
                cell = cr.report(*self.capacity, "56.5", row, col)
                self.assertEqual((cell["heading"], cell["value"]), (headings[col - 1], value))
                self.assertEqual(cell["notes"], [note])
        # The November 1941 example in §56.21 selects E and rolls a four.
        level = cr.report(*self.p179, "56.4", 2, 12)["value"]
        self.assertEqual(level, "E")
        [row] = [r for r in table["rows"] if r[0] == level]
        base = int(row[1].replace(",", ""))
        rate = int(row[3].removesuffix(" × Die Roll").replace(",", ""))
        self.assertEqual(base + 4 * rate, 21_000)

    def test_scan_decisions_and_frozen_captures(self):
        packets = (self.p100, self.p101, self.p102, self.p103, self.p104, self.p105, self.p106,
                   self.p109, self.p110, self.p133, self.p138, self.p142, self.p148, self.p172,
                   self.p173, self.p177, self.p179, self.capacity)
        for meta, result in packets:
            assessment = cr.ROOT / meta["assessment"]
            prefix = assessment.name.removesuffix("assessment.json")
            raw = {r: json.loads(assessment.with_name(f"{prefix}{r}.json").read_bytes())["charts"]
                   for r in "ab"}
            original = copy.deepcopy(raw)
            self.assertEqual(cr.reconcile(meta, raw, meta["reader_differences"]), result)
            self.assertEqual(raw, original)
            for i, item in enumerate(meta["resolutions"]):
                bad = copy.deepcopy(meta)
                bad["resolutions"].pop(i)
                with self.subTest(item=item["field"]), self.assertRaises(ValueError):
                    cr.reconcile(bad, raw, meta["reader_differences"])
        meta, _ = self.p101
        original = {r: json.loads((cr.ROOT / "data/chart-readings/p101" / f"{r}.json").read_bytes())["charts"]
                    for r in "ab"}
        for case, key, change in (
            ("19.5", "groups", lambda g: g[1].update(label="Allied")),
            ("19.5", "uncertainties", lambda u: u.append("extra")),
            ("39.5", "notes", lambda n: n.__setitem__(3, n[3] + ".")),
            ("39.5", "rows", lambda r: r[22].__setitem__(0, "Tanks")),
            ("29.61", "rows", lambda r: r[1].__setitem__(3, "109...111")),
        ):
            raw = copy.deepcopy(original)
            change(raw["b"][case][key])
            with self.subTest(case=case, key=key), self.assertRaises(ValueError):
                cr.reconcile(meta, raw, cr.compare(meta["charts"], **raw))
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "source").symlink_to(cr.ROOT / "source", target_is_directory=True)
            for meta, _ in packets:
                page = meta["page"]
                directory = Path(f"data/chart-readings/p{page}")
                target = root / directory
                shutil.copytree(cr.ROOT / directory, target, dirs_exist_ok=True)
                prefix = Path(meta["assessment"]).name.removesuffix("assessment.json")
                for file in ("a.json", "b.json", "assessment.json"):
                    path = target / (prefix + file)
                    captured = path.read_bytes()
                    path.write_bytes(captured + b" ")
                    with self.assertRaisesRegex(ValueError, "digest"):
                        cr.load(page, root=root, panel=meta["panel"])
                    path.write_bytes(captured)
