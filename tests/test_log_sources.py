"""Check the paper-field interpretations separately from entry persistence and SVGs."""

import io
import json
import sys
import unittest
from collections import Counter
from contextlib import redirect_stdout
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from campaign import logs


def field(form, key):
    return logs.source(form, key)["field"]


class LogSourceTests(unittest.TestCase):
    def test_complete_unique_coverage_and_references(self):
        logs.validate_sources()
        rulebook = logs.ROOT / "data/rulebook/blocks.jsonl"
        with rulebook.open(encoding="utf-8") as stream:
            anchors = {json.loads(line)["anchor"] for line in stream}
        counts = Counter()
        reviews = set()
        self.assertEqual(len(logs.forms()), 13)
        for name, form in logs.forms().items():
            with self.subTest(form=name):
                sheet = logs.source(name)
                scope = sheet["scope"]
                self.assertEqual(sheet["field_count"], len(form["fields"]))
                self.assertEqual(sheet["panel"], form["panel"])
                self.assertTrue(sheet["scan"].endswith(f"#page={form['page']}"))
                reviews.add(sheet["review"])
                self.assertTrue((logs.ROOT / sheet["review"]).is_file())
                for key in ("review", "annotation", "rulebook", "september"):
                    self.assertTrue((logs.ROOT / scope[key]).is_file())
                for key in (
                    "field_permissions",
                    "authoritative_copy",
                    "handoff",
                    "update_deadline",
                    "retention",
                ):
                    self.assertIsNone(scope[key])
                self.assertTrue(sheet["role"] and sheet["visibility_evidence"])
                self.assertTrue(
                    sheet["rules"][0]
                    in {"rule-4-52", "rule-4-53", "rule-4-54", "rule-4-55"}
                )
                self.assertLessEqual(set(scope["rules"] + sheet["rules"]), anchors)
                later = json.loads((logs.ROOT / scope["september"]).read_bytes())
                self.assertLessEqual(
                    set(sheet["september"]), {r["id"] for r in later["entries"]}
                )
                mapped = logs._field_map(sheet["families"])
                for item in form["fields"]:
                    family = mapped[item["id"]]
                    self.assertEqual(family["type"], item["type"])
                    self.assertTrue(family["purpose"])
                    self.assertIn("timing", family)
                    self.assertIn("unit", family)
                    self.assertLessEqual(set(family["rules"]), anchors)
                    if family["basis"] in (
                        "unlabelled",
                        "positional",
                        "inferred",
                        "conflict",
                    ):
                        self.assertTrue(family["issue"])
                    counts[item["type"]] += 1
        self.assertEqual(counts, {"text": 2332, "check": 252})
        self.assertEqual(len(reviews), 6)

    def test_cli_reads_only_requested_form_and_common_scope(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            for name in ("squadron.json", "_common.json"):
                (root / name).write_bytes((logs.SOURCES / name).read_bytes())
            with (
                patch.object(logs, "SOURCES", root),
                patch.object(logs, "forms", side_effect=AssertionError("catalog read")),
            ):
                for arg in ([], ["sgsu_06.18.ready"]):
                    output = io.StringIO()
                    with (
                        patch.object(sys, "argv", ["logs", "source", "squadron", *arg]),
                        redirect_stdout(output),
                    ):
                        logs.main()
                    result = json.loads(output.getvalue())
                    if arg:
                        self.assertNotIn("families", result)
                        self.assertEqual(result["field"]["id"], arg[0])
                        self.assertEqual(result["field"]["type"], "check")
                    else:
                        self.assertEqual(result["field_count"], 648)
                        self.assertEqual(len(result["families"]), 8)

    def test_missing_duplicate_and_out_of_range(self):
        for name in ("../forms", "_toe", "unknown", "SQUADRON"):
            with self.assertRaises(ValueError):
                logs.source(name)
        for key in ("sgsu_04.19.ready", "sgsu_01.00.ready", "sgsu_1.1.ready", "note"):
            with self.assertRaises(ValueError):
                field("squadron", key)
        self.assertEqual(field("squadron", "sgsu_03.24.fuel")["type"], "check")
        for pattern in ("{02-01}", "{00-01}", "{01-100}", "*"):
            with self.assertRaises(ValueError):
                list(logs._expand(pattern))
        with self.assertRaisesRegex(ValueError, "Multiple source"):
            logs._field_map([{"ids": ["item.{01-02}"]}, {"ids": ["item.02"]}])
        original = logs.forms()
        broken = {**original["pow"], "fields": original["pow"]["fields"][:-1]}
        with (
            patch.object(logs, "forms", return_value={**original, "pow": broken}),
            self.assertRaisesRegex(ValueError, "mismatch on pow"),
        ):
            logs.validate_sources()

    def test_open_spaces_and_paper_notes(self):
        sheet = logs.source("field-commander", "units.15.breakdown_points")
        self.assertEqual(sheet["field"]["unit"], "Breakdown Points")
        self.assertIn("Barrage", sheet["field"]["issue"])
        self.assertIn("approx", field("field-commander", "stores.other")["issue"])
        for name, key in (
            ("field-commander", "stores.total"),
            ("field-commander", "remarks.02.center"),
            ("brigade", "support.04.unit"),
            ("brigade", "trucks.empty.heavy"),
        ):
            self.assertEqual(field(name, key)["basis"], "unlabelled")
        self.assertIn(
            "Result", field("infantry-division", "maneuver.08.unit")["purpose"]
        )
        for key in ("reserves.trucks", "reserves.trucks_right"):
            self.assertEqual(field("infantry-division", key)["basis"], "positional")
        self.assertIn("Unlabelled line", logs.source("vehicle-repair")["unmapped"][0])
        self.assertIn(
            "addendum-21-63", field("vehicle-repair", "vehicles.21.location")["rules"]
        )
        self.assertIn("Paper Notes", field("brigade", "notes")["purpose"])
        log = logs.append(
            logs.new("brigade"), actor="A", values={"notes": "paper"}, note="private"
        )
        self.assertEqual(logs.current(log), {"notes": "paper"})
        self.assertEqual(log["entries"][0]["note"], "private")

    def test_supply_categories_and_timing(self):
        cargo = field("truck-control", "cargo.33.ammo")
        self.assertIn("Trucks with", cargo["issue"])
        self.assertIsNone(cargo["unit"])
        self.assertEqual(
            field("supply-dump", "dumps.12.ammo")["unit"], "Ammunition Points"
        )
        self.assertIn("immediately", field("supply-dump", "dumps.01.fuel")["timing"])
        self.assertIn(
            "requested", field("supply-requisition", "requests.07.fuel")["purpose"]
        )
        summary = logs.source("supply-summary")
        self.assertIn("General Supply Net", summary["issues"][0])
        self.assertIn("week", field("supply-summary", "needed.stores_weekly")["timing"])
        self.assertEqual(
            field("supply-summary", "available.07.stores")["timing"],
            "Currently available.",
        )

    def test_air_convoy_and_pow_qualifiers(self):
        target = field("air-mission", "missions.01.target_hex")
        self.assertIn("unruled", target["issue"])
        self.assertIsNone(field("air-mission", "missions.25.base_25")["unit"])
        self.assertIn("sep1979-072", logs.source("squadron")["september"])
        self.assertEqual(
            field("naval-convoy", "convoys.24.other")["unit"], "Replacement Points"
        )
        self.assertIn(
            "arrival", field("naval-convoy", "convoys.01.game_turn")["purpose"]
        )
        for key in ("markers.14.origin", "camps.06.origin"):
            self.assertIn("guards", field("pow", key)["purpose"])
        self.assertIn("sep1979-062", logs.source("pow")["september"])
        self.assertIn("rule-28-17", field("pow", "markers.01.guard_points")["rules"])
