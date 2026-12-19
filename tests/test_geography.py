"""Regeneration and refusal cases for the headless map evidence."""

from collections import Counter
import json
import unittest

from campaign.geography import (ROOT, amended_escarpment, check_transport, checked_patch, compare_halfaya,
                                feature, read, render)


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
            if status == "amended":
                self.assertEqual((a, b, kind, source), (
                    "D2228", "D2328", "escarpment", "data/external/sep1979-crosswalk.json:sep1979-001"))
            elif status == "checked":
                self.assertEqual(kind, "unmarked")
                self.assertIn(b, self.cells[a]["neighbors"].values())
            else:
                sources[source.split(":")[0]] += 1
        self.assertEqual(statuses, dict(observed=301, candidate=4339, disputed=1, checked=65, amended=1))
        expected = read(ROOT / "data/features/coverage.json")["input_records"]
        self.assertEqual(expected.pop("data/features/observations/luna-nile.jsonl"), 37)
        self.assertEqual(sources, expected)
        self.assertEqual(len(self.addresses), 7170)
        self.assertEqual(len(result["geography-boxes.tsv"].splitlines()), 20)
        self.assertEqual(len(result["geography-cells.tsv"].splitlines()), 7080)

    def test_september_escarpment_requires_the_exact_side_and_reciprocal_geometry(self):
        row = read(ROOT / "data/external/sep1979-crosswalk.json")["entries"][0]
        for entries in ([], [row, row], [row | {"locator": "D2227/D2328"}],
                        [row | {"print_summary": "High side D2228."}]):
            with self.assertRaises(ValueError):
                amended_escarpment(self.cells, {"entries": entries})
        for endpoint in ("D2228", "D2328"):
            with self.assertRaises(ValueError):
                amended_escarpment(self.cells | {endpoint: {"neighbors": {}}}, {"entries": [row]})

    def test_halfaya_matches_both_frozen_packets_and_all_internal_sides(self):
        expected = read(self.maps / "halfaya-readings/assessment.json")
        packets = [read(self.maps / f"halfaya-readings/{r}.json") for r in "ab"]
        packets[1]["sides"].reverse()
        interiors, crossings = compare_halfaya(self.cells, packets, self.digest)
        self.assertEqual(interiors, expected["cells"])
        self.assertEqual(crossings, expected["sides"])
        self.assertEqual(Counter(x["fill"] for x in interiors.values()),
                         dict(clear=21, coast=3, sea=1))
        self.assertEqual(Counter(x["route"] for x in crossings.values()),
                         dict(unmarked=21, track=6, road=1, unsupported=28))
        self.assertEqual(interiors["C4020"]["printed"], ["?020", None])
        self.assertEqual(interiors["C3721"]["points"], ["village_bir"])
        self.assertEqual(crossings["C3821/C3922"]["high_side"], "C3821")
        self.assertEqual(crossings["C4020/C4021"]["marks"],
                         ["blue_bars", "border", "road", "slope"])
        self.assertEqual(crossings["C4019/C4020"], dict(
            marks=["track", "unfinished_railroad"], high_side=None, uncertain=True, route="track"))
        for key in ("C3920/C4019", "C3920/C4020", "C3822/C3922", "C3722/C3821",
                    "C3821/C3921", "C3922/C4021", "C4020/C4121"):
            self.assertTrue(crossings[key]["uncertain"])
            self.assertEqual(crossings[key]["route"], "unsupported")

    def test_halfaya_rejects_missing_conflicting_or_disconnected_evidence(self):
        def packets():
            return [read(self.maps / f"halfaya-readings/{r}.json") for r in "ab"]

        for mutate in (
            lambda p: p["sides"].pop(),
            lambda p: p["cells"].append(p["cells"][0]),
            lambda p: p["cells"][0].update(terrain="coast"),
            lambda p: p["cells"][0].update(features=[]),
            lambda p: next(x for x in p["sides"] if x.get("high_side")).update(ink_face=None),
            lambda p: p.update(page=189),
        ):
            pair = packets()
            mutate(pair[1])
            with self.assertRaises(ValueError):
                compare_halfaya(self.cells, pair, self.digest)
        pair = packets()
        side = next(x for x in pair[1]["sides"] if x["features"] == ["track"])
        side["uncertainties"] = ["unclear"]
        key = "/".join(sorted(side[k] for k in ("a", "b")))
        self.assertEqual(compare_halfaya(self.cells, pair, self.digest)[1][key]["route"], "unsupported")

    def test_capuzzo_requires_agreement_and_only_the_separate_branch_in_doubt(self):
        for reader, change in (
            ("a", {"uncertainties": ["track unclear"]}),
            ("b", {"uncertainties": ["track unclear"]}),
            ("a", {"features": ["unfinished_railroad"]}),
            ("b", {"features": ["track", "unfinished_railroad", "blue_bars"]}),
        ):
            with self.subTest(reader=reader, change=change):
                pair = [read(self.maps / f"halfaya-readings/{r}.json") for r in "ab"]
                sides = pair["ab".index(reader)]["sides"]
                next(s for s in sides if (s["a"], s["b"]) == ("C4019", "C4020")).update(change)
                _, crossings = compare_halfaya(self.cells, pair, self.digest)
                self.assertEqual(crossings["C4019/C4020"]["route"], "unsupported")

    def test_halfaya_requires_the_chart_and_track_amendment(self):
        chart = read(ROOT / "data/terrain-review/chart.json")
        addenda = read(ROOT / "data/external/sep1979-crosswalk.json")
        with self.assertRaises(ValueError):
            check_transport(chart, {"entries": []})
        chart["rows"]["r13"]["breakdown"]["literal"] = "1/4[6]"
        with self.assertRaises(ValueError):
            check_transport(chart, addenda)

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
