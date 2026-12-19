import copy
import json
import subprocess
import sys
import unittest

import pymupdf

from campaign import evidence as ev


class EvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = ev.read(ev.DATA / "index.json")
        cls.records = cls.data["records"]
        cls.by_id = {r["id"]: r for r in cls.records}
        cls.pdf = pymupdf.open(ev.PDF)
        cls.addClassCleanup(cls.pdf.close)

    def check_annotation(self, record):
        ev.check_annotation(record, self.by_id, self.pdf, self.data["source_sha256"])

    def test_coverage_and_rebuild(self):
        counts = ev.materialize(check=True)
        report = ev.read(ev.DATA / "coverage.json")
        self.assertEqual(report["index_sha256"], ev.digest(ev.DATA / "index.json"))
        self.assertEqual(counts["total"], 1765)
        self.assertEqual(counts["kind"], {"rule": 1737, "addendum": 21, "chart": 7})
        self.assertEqual(len(report["sections"]), 65)
        self.assertEqual(
            sum(s["total"] for s in report["sections"].values()), len(self.records)
        )
        self.assertEqual(len(self.by_id), len(self.records))
        self.assertEqual(
            [r["kind"] for r in self.records if r["number"] == "12.0"],
            ["rule", "addendum"],
        )
        self.assertEqual(self.by_id["rule-47-7"]["source"]["printed_number"], "42.7")

    def test_pilot(self):
        team = self.by_id["rule-2-3"]
        pasta = self.by_id["rule-52-6"]
        self.assertEqual(team["status"], "reviewed")
        self.assertEqual(team["annotation"]["review"]["outcome"], "accepted")
        self.assertIn("addendum-3-6", team["annotation"]["addenda"])
        self.assertEqual(team["source"]["page"], 4)
        self.assertEqual(pasta["source"]["page"], 69)
        self.assertEqual(pasta["status"], "disputed")
        self.assertIsNone(pasta["annotation"]["review"])
        self.assertEqual(pasta["annotation"]["clauses"][0]["costs"][0]["quantity"], "1")
        self.assertEqual(len(pasta["annotation"]["issues"]), 2)
        self.assertTrue(
            all(x["modality"] == "guidance" for x in team["annotation"]["clauses"])
        )
        self.assertNotIn(
            "competently.          7", team["annotation"]["readings"][-1]["verbatim"]
        )

    def test_schema_rejects_missing_fields(self):
        data = copy.deepcopy(self.data)
        record = next(r for r in data["records"] if r["annotation"])
        del record["annotation"]["clauses"][0]["visibility"]
        self.assertIsNotNone(next(ev.validator().iter_errors(data), None))

    def test_broken_anchors(self):
        for defect in (
            "duplicate",
            "box",
            "reading",
            "crosslink",
            "addendum",
            "source",
        ):
            record = copy.deepcopy(self.by_id["rule-2-3"])
            annotation = record["annotation"]
            if defect == "duplicate":
                annotation["clauses"].append(annotation["clauses"][0])
            if defect == "box":
                annotation["readings"][0]["box_pt"][2] = 7000
            if defect == "reading":
                annotation["clauses"][0]["readings"].append("unknown")
            if defect == "crosslink":
                annotation["cross_references"][0]["target"] = "rule-0-0"
            if defect == "addendum":
                annotation["addenda"] = ["rule-1-0"]
            if defect == "source":
                annotation["source_sha256"] = "0" * 64
            with self.subTest(defect=defect), self.assertRaises(ValueError):
                self.check_annotation(record)

    def test_reject_self_or_stale_review(self):
        record = copy.deepcopy(self.by_id["rule-2-3"])
        note = record["annotation"]
        note["addenda"] = []
        note["review"] = {
            "reviewer": note["author"].upper(),
            "outcome": "accepted",
            "notes": "test",
            "at": "2026-01-01T12:00:00Z",
            "digest": ev.review_digest(record),
        }
        record["status"] = "reviewed"
        with self.assertRaisesRegex(ValueError, "own reading"):
            self.check_annotation(record)
        note["review"]["reviewer"] = "separate-test-reader"
        note["readings"][0]["verbatim"] += " changed"
        with self.assertRaisesRegex(ValueError, "stale"):
            self.check_annotation(record)

    def test_section_query(self):
        result = subprocess.run(
            [
                sys.executable,
                "-m",
                "campaign.evidence",
                "section",
                "52",
                "--limit",
                "2",
                "--offset",
                "1",
            ],
            capture_output=True,
            check=True,
            text=True,
        )
        page = json.loads(result.stdout)
        self.assertEqual(len(page["records"]), 2)
        self.assertEqual(page["records"][0]["id"], "rule-52-1")
        self.assertEqual(page["total"], len(ev.section(self.records, 52)))
