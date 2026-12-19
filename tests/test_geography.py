"""Regeneration and refusal cases for the headless map evidence."""

from collections import Counter
import json
import unittest

from campaign.geography import ROOT, checked_patch, feature, read, render


class GeographyTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with (ROOT / "data/semantic/hexes.jsonl").open() as stream:
            cls.cells = {h["id"]: h for h in map(json.loads, stream)}
        cls.addresses = {k: h["id"] for h in cls.cells.values() for k in [h["id"], *h["aliases"]]}
        cls.maps = ROOT / "data/map"
        cls.digest = read(cls.maps / "seam-topology.json")["pdf_sha256"]

    def test_rebuild_and_inventory(self):
        result = render()
        for name, content in result.items():
            self.assertEqual((ROOT / "engine/fixtures" / name).read_bytes(), content.encode(), name)
        rows = result["geography-marks.tsv"].splitlines()[1:]
        sources, statuses = Counter(), Counter()
        for raw in rows:
            a, b, kind, status, source = raw.split("\t")
            statuses[status] += 1
            if status == "checked":
                self.assertEqual(kind, "unmarked")
                self.assertIn(b, self.cells[a]["neighbors"].values())
            else:
                sources[source.split(":")[0]] += 1
        self.assertEqual(statuses, dict(observed=301, candidate=4339, disputed=1, checked=44))
        expected = read(ROOT / "data/features/coverage.json")["input_records"]
        self.assertEqual(expected.pop("data/features/observations/luna-nile.jsonl"), 37)
        self.assertEqual(sources, expected)
        self.assertEqual(len(self.addresses), 7170)
        self.assertEqual(len(result["geography-boxes.tsv"].splitlines()), 20)
        self.assertEqual(len(result["geography-cells.tsv"].splitlines()), 7080)

    def test_missing_uncertain_and_duplicate_patch_evidence_fail_closed(self):
        def packets():
            return [read(self.maps / f"route-readings/{r}.json") for r in "ab"]

        for mutate in (
            lambda p: p["sides"].pop(),
            lambda p: p["sides"].append(p["sides"][0]),
            lambda p: p["cells"][0].update(printed="1118"),
            lambda p: p["cells"][0].update(features=["port"]),
            lambda p: p["sides"][0].update(uncertainties=["track"]),
            lambda p: p.update(source_sha256="wrong"),
        ):
            readings = packets()
            mutate(readings[1])
            with self.assertRaises(ValueError):
                checked_patch(self.cells, readings, self.digest)

    def test_printed_alias_and_canonical_endpoint_must_refer_to_one_cell(self):
        row = dict(hex="A2033", to="B1901", page=188, scan_id="A2033/A1934",
                   kind="track", status="candidate")

        def check(**edits):
            return feature(row | edits, "routes", "test", self.cells, self.addresses)

        self.assertEqual(check()[:2], ("A2033", "B1901"))
        for changes in (
            dict(scan_id="A2033/A1933"), dict(scan_id="A2033/a1934"),
            dict(to="B1902", scan_id="A2033/B1902", other_page=189),
            dict(to="A2033", scan_id="A2033/A2033"), dict(to=None), dict(page=189),
            dict(kind="port"), dict(status="checked"), dict(high_side="A2033"),
        ):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                check(**changes)


if __name__ == "__main__":
    unittest.main()
