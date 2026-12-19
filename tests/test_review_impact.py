"""Exercise dependency changes without touching review history or requiring a PDF."""

import contextlib
import copy
import io
import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from campaign import evidence
from campaign import review_impact as impact


class ReviewImpactTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        files = [impact.INDEX, impact.PILOT, impact.CHART, impact.REGISTRY, impact.SEPTEMBER]
        for pattern in ("data/rules/*.txt", "data/evidence/annotations/*.json"):
            files.extend(p.relative_to(impact.ROOT) for p in impact.ROOT.glob(pattern))
        for path in files:
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(impact.ROOT / path, self.root / path)
        self.tree = impact.Snapshot(self.root)
        self.base = impact.load(self.tree)

    def write(self, path, value):
        (self.root / path).write_text(json.dumps(value), encoding="utf-8")

    def report(self):
        return impact.compare(self.base, impact.load(self.tree))

    def isolate_reviews(self, keep):
        # Keep real citations and transcript anchors while bounding the set of
        # annotations so new review batches cannot expand the expected closure.
        index = self.tree.read(impact.INDEX)
        for row in index["records"]:
            if row["id"] not in keep:
                row["annotation"] = None
                row["status"] = "indexed"
        self.write(impact.INDEX, index)
        for path in [self.root / impact.PILOT, *(self.root / impact.BATCHES).glob("*.json")]:
            notes = self.tree.read(path)
            self.write(path, {key: notes[key] for key in keep if key in notes})
        self.base = impact.load(self.tree)
        self.assertEqual(set(self.base.decisions), keep)

    def isolate_rule_2_3_reviews(self):
        self.isolate_reviews({"rule-2-3", "rule-1-0", "rule-2-2", "rule-8-35", "rule-52-6"})
        self.assertEqual(impact.dependents(self.base, "rule-2-3")["direct"], ["rule-1-0"])
        self.assertEqual(self.base.decisions["rule-8-35"], "reviewed")

    def assert_rule_2_3_impact(self, report, cause):
        self.assertEqual(report["requires_scrutiny"], ["rule-1-0", "rule-2-2", "rule-2-3"])
        affected = report["affected_annotations"]
        self.assertNotIn("rule-8-35", affected)
        path = [] if cause == "rule-2-3" else [cause]
        for key in ("rule-2-3", "rule-1-0", "rule-2-2"):
            path.append(key)
            self.assertEqual(affected[key]["paths"][cause], path)

    def test_chart_note_changes_without_intrinsic_change(self):
        self.isolate_reviews({"rule-8-37", "rule-8-35", "rule-8-31", "rule-2-3"})
        self.assertEqual(self.base.decisions["rule-2-3"], "reviewed")
        original_chart = self.tree.read(impact.CHART)
        original = self.tree.read(impact.INDEX)
        for field in ("text", "attached_to"):
            with self.subTest(field=field):
                chart = copy.deepcopy(original_chart)
                note = chart["notes"]["8"]
                note[field] += "!" if field == "text" else ["r01.label"]
                self.write(impact.CHART, chart)
                report = self.report()
                self.assertEqual(report["inputs"], {impact.CHART: {"changed": ["note.8"]}})
                self.assertEqual(report["requires_scrutiny"], ["rule-8-35", "rule-8-37"])
                affected = report["affected_annotations"]
                # The chart's later correction also links the indexed §8.33.
                # Its disputed dependent is affected but has no review to reopen.
                chart_path = [impact.CHART, "chart-8-37"]
                expected = {
                    "rule-8-37": ("reviewed", [*chart_path, "rule-8-37"]),
                    "rule-8-35": ("reviewed", [*chart_path, "rule-8-37", "rule-8-35"]),
                    "rule-8-31": ("disputed", [*chart_path, "rule-8-33", "rule-8-31"]),
                }
                self.assertEqual(set(affected), set(expected))
                for key, (status, path) in expected.items():
                    self.assertEqual(affected[key], {"base": status, "current": status,
                                                     "paths": {impact.CHART: path}})
                # Rewriting every inventory row cannot renew a dependent review.
                self.write(impact.INDEX, original)
                self.assertEqual(report, self.report())
                self.write(impact.CHART, original_chart)
                self.assertEqual(self.report(), {"inputs": {}, "affected_annotations": {},
                                                 "requires_scrutiny": []})

    def test_missing_chart_and_reverse_cycles(self):
        (self.root / impact.CHART).unlink()
        result = self.report()
        self.assertEqual(result["inputs"][impact.CHART]["input"], "deleted")
        self.assertIn("current_unresolved", result["inputs"][impact.CHART])
        self.assertIn("rule-8-35", result["requires_scrutiny"])
        graph = impact.load(self.tree)
        self.assertIn("rule-8-35", impact.compare(graph, graph)["requires_scrutiny"])
        reverse = impact.dependents(graph, "rule-7-12")
        self.assertIn("rule-5-1", reverse["direct"])
        self.assertNotIn("rule-7-12", reverse["paths"])
        for path in reverse["paths"].values():
            self.assertEqual(len(path), len(set(path)))
        with self.assertRaises(ValueError):
            impact.dependents(graph, "rule-unknown")

    def test_deleted_target_and_missing_note(self):
        index = self.tree.read(impact.INDEX)
        index["records"] = [r for r in index["records"] if r["id"] != "addendum-3-6"]
        self.write(impact.INDEX, index)
        chart = self.tree.read(impact.CHART)
        del chart["notes"]["11"]
        self.write(impact.CHART, chart)
        result = self.report()
        self.assertEqual(result["inputs"]["addendum-3-6"]["input"], "deleted")
        self.assertIn("rule-2-3", result["requires_scrutiny"])
        self.assertIn("incomplete note.11", result["inputs"][impact.CHART]["current_unresolved"])

    def test_new_and_removed_refs_and_stale_annotation(self):
        self.isolate_rule_2_3_reviews()
        notes = self.tree.read(impact.PILOT)
        refs = notes["rule-2-3"]["cross_references"]
        refs.append({"target": "rule-missing", "relation": "context", "reason": "fixture"})
        self.write(impact.PILOT, notes)
        report = self.report()
        self.assert_rule_2_3_impact(report, "rule-2-3")
        self.assertEqual(report["inputs"]["rule-2-3"]["added"], ["rule-missing"])
        self.assertIn("current_unresolved", report["inputs"]["rule-missing"])
        old = impact.load(self.tree)
        removed = impact.compare(old, self.base)
        self.assert_rule_2_3_impact(removed, "rule-2-3")
        self.assertEqual(removed["inputs"]["rule-2-3"]["removed"], ["rule-missing"])

    def test_indexed_addendum_body_and_issue_only_reference(self):
        self.isolate_rule_2_3_reviews()
        path = "data/rules/land.txt"
        text = self.tree.text(path)
        self.assertIn("CNA relies heavily", text)
        (self.root / path).write_text(text.replace("CNA relies heavily", "CNA relies"),
                                      encoding="utf-8")
        result = self.report()
        self.assert_rule_2_3_impact(result, "addendum-3-6")
        self.assertEqual(result["inputs"]["addendum-3-6"]["changed"], ["transcript"])
        notes = self.tree.read(impact.PILOT)
        notes["rule-52-6"]["issues"][0]["addenda"] = ["addendum-3-6"]
        self.write(impact.PILOT, notes)
        query = impact.dependents(impact.load(self.tree), "addendum-3-6")
        self.assertIn("rule-52-6", query["direct"])
        self.assertIn("unchecked addenda", result["inputs"]["rule-52-6"]["current_unresolved"])

    def test_bibliography_only_reflow_does_not_change_the_final_rule(self):
        self.isolate_reviews({"rule-2-1"})
        path = "data/rules/campaign-notes.txt"
        text = self.tree.text(path)
        joined = "No 4076. 1:100,000\n\nWorld (Africa)."
        self.assertIn(joined, text)
        (self.root / path).write_text(text.replace(joined, "No 4076.\n\n1:100,000 World (Africa)."),
                                      encoding="utf-8")
        self.assertEqual(self.report(), {"inputs": {}, "affected_annotations": {},
                                         "requires_scrutiny": []})

    def test_final_rule_prose_survives_a_moving_designer_notes_boundary(self):
        self.isolate_reviews({"rule-2-1"})
        path = "data/rules/campaign-notes.txt"
        original = self.tree.text(path)
        for old, new, expected in [
            ("We hope that the amount of fun is just as great.", "New ending.", "New ending."),
            ("DESIGNER’S NOTES", "DESIGNER’S NOTES in prose.\n\nNew text.\n\nDESIGNER’S NOTES",
             "New text."),
        ]:
            with self.subTest(edit=old):
                self.assertIn(old, original)
                (self.root / path).write_text(original.replace(old, new), encoding="utf-8")
                after = impact.load(self.tree)
                transcript = after.inputs["rule-65-0"]["transcript"]
                self.assertIn(expected, "\n".join(transcript))
                self.assertNotIn("DESIGNER’S NOTES", transcript)
                for base, current in [(self.base, after), (after, self.base)]:
                    result = impact.compare(base, current)
                    self.assertEqual(result["inputs"], {"rule-65-0": {"changed": ["transcript"]}})
                    self.assertEqual(result["requires_scrutiny"], ["rule-2-1"])

    def test_uncertain_designer_notes_boundary_keeps_the_tail_and_reports_it(self):
        self.isolate_reviews({"rule-2-1"})
        path = "data/rules/campaign-notes.txt"
        original = self.tree.text(path)
        for replacement in ["DESIGNER’S NOTES in prose", "DESIGNER’S NOTES\n\nDESIGNER’S NOTES"]:
            with self.subTest(replacement=replacement):
                # A matching heading on the following page cannot repair p. 89.
                text = original.replace("DESIGNER’S NOTES", replacement) + "\nDESIGNER’S NOTES\nTail edit.\n"
                (self.root / path).write_text(text, encoding="utf-8")
                after = impact.load(self.tree)
                self.assertEqual(after.inputs["rule-65-0"]["transcript"][-1], "Tail edit.")
                report = impact.compare(self.base, after)
                issues = report["inputs"]["rule-65-0"]["current_unresolved"]
                self.assertTrue(any("DESIGNER’S NOTES boundary on p. 89" in s for s in issues))
                self.assertEqual(report["requires_scrutiny"], ["rule-2-1"])

    def test_final_rule_without_a_boundary_keeps_appended_prose(self):
        path = "data/rules/logistics.txt"
        with (self.root / path).open("a", encoding="utf-8") as out:
            out.write("\nA further paragraph of the final rule.\n")
        self.assertEqual(self.report()["inputs"]["rule-54-14"], {"changed": ["transcript"]})

    def test_changed_interpretation_even_after_digest_replacement(self):
        index = self.tree.read(impact.INDEX)
        row = next(r for r in index["records"] if r["id"] == "rule-7-12")
        note = row["annotation"]
        note["clauses"][0]["normalized"] += " (changed)"
        self.write(impact.INDEX, index)
        self.assertIn("stale intrinsic digest", self.report()["inputs"][row["id"]]["current_unresolved"])
        note["review"]["digest"] = evidence.review_digest(row)
        path = f"{impact.BATCHES}/movement-foundations.json"
        notes = self.tree.read(path)
        notes[row["id"]] = note
        self.write(path, notes)
        self.write(impact.INDEX, index)
        report = self.report()
        self.assertNotIn("current_unresolved", report["inputs"][row["id"]])
        self.assertIn("rule-5-1", report["requires_scrutiny"])
        self.assertIn(row["id"], report["requires_scrutiny"])

    def test_separate_later_sources_and_newly_linked_correction(self):
        self.isolate_rule_2_3_reviews()
        chart = self.tree.read(impact.CHART)
        chart["later_lead"]["scan"]["proposals"][0]["description"] += "?"
        self.write(impact.CHART, chart)
        self.assertIn("rule-8-35", self.report()["requires_scrutiny"])
        shutil.copyfile(impact.ROOT / impact.CHART, self.root / impact.CHART)
        later = self.tree.read(impact.SEPTEMBER)
        entry = next(e for e in later["entries"] if e["id"] == "sep1979-021")
        entry["description"] += "?"
        self.write(impact.SEPTEMBER, later)
        self.assertIn("rule-8-35", self.report()["requires_scrutiny"])
        entry["description"] = entry["description"][:-1]
        other = next(e for e in later["entries"] if not e["local_anchors"])
        other["description"] += "?"
        self.write(impact.SEPTEMBER, later)
        self.assertFalse(self.report()["requires_scrutiny"])
        other["local_anchors"].append("rule-2-3")
        self.write(impact.SEPTEMBER, later)
        self.assert_rule_2_3_impact(self.report(), other["id"])
        self.write(impact.CROSSWALK, {"print_source": {"id": "spi-sep1979-scan"}, "status": "pending",
                    "entries": [{"id": e["id"]} for e in later["entries"]]})
        self.base = impact.load(self.tree)
        crosswalk = self.tree.read(impact.CROSSWALK)
        matched = next(e for e in crosswalk["entries"] if e["id"] == entry["id"])
        matched["print_summary"] = "changed"
        self.write(impact.CROSSWALK, crosswalk)
        self.assertIn("rule-8-35", self.report()["requires_scrutiny"])

    def test_explicit_git_base_without_project_history(self):
        def git(*args):
            subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True)

        git("init", "-q")
        git("add", "data")
        git("-c", "user.name=Fixture", "-c", "user.email=test@example.org",
            "commit", "-qm", "public fixture")
        frozen = impact.Snapshot(self.root, "HEAD")
        self.assertEqual(impact.load(frozen), self.base)
        (self.root / impact.CHART).unlink()
        with patch.object(impact, "Snapshot", side_effect=[self.tree, frozen]):
            with contextlib.redirect_stdout(io.StringIO()) as stdout:
                self.assertEqual(impact.main(["--base", "HEAD", "--json"]), 1)
            self.assertEqual(json.loads(stdout.getvalue())["base"], frozen.commit)
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as exc:
            impact.main([])
        self.assertEqual(exc.exception.code, 2)
