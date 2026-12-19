"""Exercise the operational Markdown graph independently of any Rust build."""

import re
import unittest
from contextlib import redirect_stdout
from dataclasses import replace
from io import StringIO

from tools import engine_work as work


def example(*rows):
    return work.parse(
        "\n".join([work.HEADER, *(f"| {r} | §1 `1234567` | Act |" for r in rows)])
    )


class FullCampaignTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tasks = work.parse((work.DOCS / "engine-work.md").read_text())

    def test_one_release_path_and_explicit_competitive_gate(self):
        with redirect_stdout(StringIO()):
            work.main(["--check"])
        # In the checked acyclic graph every other row must feed baseline.
        inputs = {i for t in self.tasks.values() for i in t.build + t.join}
        self.assertEqual(self.tasks.keys() - inputs, {"baseline"})
        self.assertIn("G4", self.tasks["baseline"].build)
        for row in self.tasks.values():
            self.assertTrue(row.bot.startswith(("Act ", "Observe ")), row.name)

    def test_full_campaign_sections_and_imported_opening(self):
        # §65 is closing material. §§64.3–4 import setup and initiative
        # from §60 without adding the standalone Italian scenario.
        domains = {
            int(n)
            for task in self.tasks.values()
            for n in re.findall(r"§(\d+)", task.scope)
        }
        self.assertEqual(
            domains,
            {*range(1, 32), *range(33, 47), *range(48, 58), 59, 60, 64},
        )
        self.assertIn("§60", self.tasks["opening"].scope)
        self.assertIn("§48", self.tasks["full-clock"].scope)

    def test_alternate_scenarios_and_abstract_exercises_stay_off_the_graph(self):
        archived = {
            "alamein",
            "crusader",
            "engagement",
            "engagement-turn",
            "fox",
            "italians",
            "land-arrivals",
            "land-barrage",
            "land-rollover",
            "modes",
            "renewed-contact",
            "scenarios",
            "simplified",
            "supply-plan",
        }
        self.assertEqual(self.tasks.keys() & archived, set())

    def test_full_clock_feeds_the_turn_and_the_campaign_through_turn_111(self):
        for name, required in (
            ("opening", {"setup", "initiative"}),
            ("turn", {"full-clock"}),
            ("campaign", {"opening", "turn", "victory"}),
            ("endurance", {"campaign"}),
            ("baseline", {"endurance"}),
        ):
            row = self.tasks[name]
            self.assertEqual(required - set(row.build + row.join), set(), name)
        scope = self.tasks["campaign"].scope
        for turn, stage in ((1, 1), (111, 3)):
            self.assertRegex(scope, rf"(?i)\b(?:turn|GT)\s*{turn}\b,?\s+stage\s*{stage}\b")
        self.assertNotRegex(scope, r"(?i)\b(?:turn|GT)\s*26\b,?\s+stage\s*3\b")


class EngineWorkTests(unittest.TestCase):
    def test_build_can_start_before_join(self):
        tasks = example("a | bot* | - | -", "b | build | - | -", "c | build | a | b")
        work.check(tasks, {})
        self.assertFalse(work.ready(tasks["a"], tasks, {}))
        self.assertTrue(work.ready(tasks["c"], tasks, {}))
        tasks["c"] = replace(tasks["c"], stage="join")
        work.check(tasks, {})
        self.assertFalse(work.ready(tasks["c"], tasks, {}))
        for name in ("a", "b"):
            tasks[name] = replace(tasks[name], stage="integrated", active=False)
        self.assertTrue(work.ready(tasks["c"], tasks, {}))

    def test_checks_both_edges_claims_and_formal_gate(self):
        for rows, message in (
            (("a | build | - | missing",), "unknown"),
            (("a | build | b | -", "b | build | - | a"), "cycle"),
            (("a | build | - | -", "b | build* | a | -"), "advanced"),
            (("a | review | - | -", "b | verify | a | -"), "advanced"),
            (("a | bot | - | -", "b | join* | - | a"), "advanced"),
        ):
            with self.subTest(rows=rows), self.assertRaisesRegex(ValueError, message):
                work.check(example(*rows), {})
        tasks = example("a | build | G4 | -")
        self.assertFalse(work.ready(tasks["a"], tasks, {"G4": False}))
        self.assertTrue(work.ready(tasks["a"], tasks, {"G4": True}))

    def test_malformed_rows_and_absent_evidence(self):
        with self.assertRaisesRegex(ValueError, "duplicate"):
            example("a | build | - | -", "a | build | - | -")
        with self.assertRaisesRegex(ValueError, "revision"):
            work.parse(work.HEADER + "\n| a | review | - | - | unverified | Act |")
        with self.assertRaisesRegex(ValueError, "stage"):
            example("a | done | - | -")
