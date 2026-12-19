"""The ambiguity register indexes evidence without granting review or play status."""

import json
import tempfile
import unittest
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path

from campaign import ambiguities as register

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data"


def query(*args):
    out = StringIO()
    with redirect_stdout(out):
        register.main(list(args))
    return json.loads(out.getvalue())


class AmbiguitiesTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = register.register()

    def test_all_live_issues_and_provenance_survive(self):
        evidence = DATA / "evidence"
        expected = {}
        for file in [
            evidence / "pilot.json",
            *(evidence / "annotations").glob("*.json"),
        ]:
            for anchor, note in json.loads(file.read_text()).items():
                for issue in note["issues"]:
                    key = f"{anchor}/{issue['id']}"
                    self.assertNotIn(key, expected)
                    expected[key] = issue
                    row = self.rows[key]
                    self.assertEqual(row["file"], str(file.relative_to(ROOT)))
                    self.assertEqual(row["source_sha256"], note["source_sha256"])
                    self.assertIn(row["reading"], note["readings"])
                    self.assertEqual(row["reading"]["id"], issue["reading"])
                    self.assertIn(row["reading"]["page"], row["pages"])
                    self.assertEqual(
                        row["status"],
                        "open" if issue["disposition"] is None else "recorded",
                    )
        self.assertEqual(
            {
                k: v["issue"]
                for k, v in self.rows.items()
                if v["source"] == "annotation"
            },
            expected,
        )
        self.assertEqual(list(self.rows), sorted(self.rows))
        counts = query("--check")
        self.assertEqual(counts["total"], len(self.rows))
        self.assertEqual(counts["source"]["annotation"], len(expected))
        self.assertEqual(counts, query())

    def test_chart_exceptions_and_scope(self):
        chart = json.loads((DATA / "chart-readings/p099/assessment.json").read_text())
        endpoint, gap, overlap = chart["charts"]["15.79"]["loss_coverage"]["exceptions"]
        rows = {r["id"]: r for r in query("--page", "99", "--rule", "15.79", "--json")}
        recorded = rows["chart-15-79/attacker-endpoint"]
        self.assertEqual(recorded["status"], "recorded")
        self.assertIn(endpoint["printed"], recorded["issue"]["disposition"])
        self.assertEqual(gap["gap"], ["34", "35", "36"])
        self.assertEqual(overlap["overlap"], ["24", "25", "26", "31", "32", "33"])
        for issue, defect in (("gap", gap), ("overlap", overlap)):
            row = rows["rule-15-79/" + issue]
            self.assertEqual(row["status"], "open")
            for roll in defect[issue]:
                self.assertIn(roll, row["issue"]["description"])
        self.assertEqual(rows["rule-15-79/overlap"]["september"], ["sep1979-040"])
        morale = query("rule-17-4/missing-roll")
        self.assertEqual(morale["pages"], [100])
        self.assertIn("56", morale["issue"]["description"])
        self.assertEqual(morale["status"], "open")
        chart = json.loads((ROOT / morale["chart"]).read_text())
        self.assertEqual(
            chart["charts"]["17.4"]["coverage"]["exceptions"][0]["gap"], ["56"]
        )

    def test_open_terrain_fields_and_related_issues(self):
        chart = json.loads((DATA / "terrain-review/chart.json").read_text())
        cells = {
            f"chart-8-37/{row}-{col.replace('_', '-')}"
            for row, positions in chart["rows"].items()
            for col, cell in positions.items()
            if cell["kind"] == "unresolved"
        }
        self.assertEqual(len(cells), 9)
        matches = {
            row["id"]
            for row in query(
                "--page", "70", "--rule", "8.37", "--status", "open", "--json"
            )
        }
        self.assertTrue(cells <= matches)
        self.assertTrue(
            {
                "rule-8-46/track-entry",
                "chart-8-37/track-entry",
                "chart-8-37/note-4-attachment",
                "rule-23-21/entry-cost",
            }
            <= matches
        )
        found = query("--search", "heaVY veGETation", "--page", "70", "--json")
        self.assertIn("chart-8-37/r04-breakdown", {r["id"] for r in found})

    def test_breakdown_stop_queries_preserve_open_readings(self):
        losses = {r["id"] for r in query("--rule", "21.35", "--json")}
        self.assertTrue({"rule-21-34/third", "breakdown/single-truck"} <= losses)
        stops = {r["id"] for r in query("--rule", "21.26", "--json")}
        self.assertTrue(
            {
                "breakdown/repeat-at-cap",
                "breakdown/below-table-roll",
                "rule-5-2/breakdown-coverage",
            }
            <= stops
        )
        table = {
            r["id"]: r for r in query("--rule", "21.38", "--page", "102", "--json")
        }
        for key in (
            "rule-21-0/dice",
            "rule-21-31/dice",
            "rule-21-34/dice",
            "rule-21-34/third",
            "rule-21-37/sandstorm-basis",
            "rule-21-38/sandstorm-basis",
            "breakdown/repeat-at-cap",
            "breakdown/below-table-roll",
            "breakdown/single-truck",
        ):
            self.assertEqual(table[key]["status"], "open")
            self.assertEqual(
                table[key]["chart"], "data/chart-readings/p102/assessment.json"
            )
        for key in ("rule-21-12/m13-rating", "rule-21-26/m13-rating"):
            self.assertIn(key, stops)
            self.assertEqual(table[key]["september"], ["sep1979-052"])

    def test_fuel_examples_are_not_rulings(self):
        rows = {
            r["id"]: r
            for r in query(
                "--source",
                "supplement",
                "--status",
                "open",
                "--search",
                "fuel/",
                "--json",
            )
        }
        rounding = rows["fuel/rounding"]
        self.assertTrue({67, 106} <= set(rounding["pages"]))
        self.assertEqual(rounding["september"], ["sep1979-097"])
        for fragment in ("12 CP at rate 4", "12 FP", "0.8 FP for 1 CP", "no 12 CP row"):
            self.assertIn(fragment, rounding["issue"]["description"])
        self.assertIn("1.6 FP", rounding["issue"]["impact"])
        self.assertIn("49.16", rows["fuel/segments"]["rules"])
        self.assertIn("49.14", rows["fuel/partial-supply"]["rules"])
        self.assertTrue(all(r["issue"]["disposition"] is None for r in rows.values()))
        self.assertFalse(query("--rule", "49.130", "--json"))

    def test_invalid_links_cannot_replace_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "data/ambiguities/sample.json"
            path.parent.mkdir(parents=True)
            for text, message in (
                ('{"a/b":{"issue":{}}}', "Cannot replace"),
                ('{"a/c":{"rules":["4.1"]}}', "Unknown issue link"),
                ('{"a/b":{}, "a/b":{}}', "Duplicate JSON key"),
                ('{"a/b":{"status":"accepted"}}', "Invalid supplement fields"),
                ('{"a/b":{"chart":"data/missing.json"}}', "Missing chart"),
            ):
                with (
                    self.subTest(text=text),
                    self.assertRaisesRegex(ValueError, message),
                ):
                    path.write_text(text)
                    register._supplement(root, {"a/b": {"source": "annotation"}})
