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


class EngineWorkTests(unittest.TestCase):
    def test_campaign_has_all_sections_and_no_unconsumed_branches(self):
        tasks = work.parse((work.DOCS / "engine-work.md").read_text())
        with redirect_stdout(StringIO()):
            work.main(["--check"])
        inputs = {i for t in tasks.values() for i in t.build + t.join}
        self.assertEqual(tasks.keys() - inputs, {"baseline"})
        self.assertIn("G4", tasks["baseline"].build)
        domains = {
            int(n) for task in tasks.values() for n in re.findall(r"§(\d+)", task.scope)
        }
        self.assertEqual(domains, set(range(1, 66)))
        for row in tasks.values():
            self.assertTrue(row.bot.startswith(("Act ", "Observe ")), row.name)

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
