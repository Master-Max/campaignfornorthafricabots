"""Source and regeneration checks for the September full campaign fixture."""
import csv
import json
import unittest
from collections import Counter

from campaign import campaign_setup as setup


class CampaignSetupTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.output = setup.build()
        cls.rows = list(csv.DictReader(cls.output["setup.tsv"].splitlines(), delimiter="\t"))

    def test_rebuild(self):
        self.assertEqual(self.output, setup.build())
        for name, data in self.output.items():
            self.assertEqual((setup.FIXTURES / name).read_bytes(), data.encode())

    def test_catalog_and_counts(self):
        pieces = {}
        for line in (setup.ROOT / "data/semantic/counters.jsonl").read_text().splitlines():
            piece = json.loads(line)
            self.assertNotIn(piece["id"], pieces)
            pieces[piece["id"]] = piece
        counts = Counter()
        singles = set()
        for r in self.rows:
            candidates = r["candidates"].split(",") if r["candidates"] != "-" else []
            counts[r["side"], min(len(candidates), 2)] += 1
            if len(candidates) == 1:
                self.assertNotIn(candidates[0], singles)
                singles.add(candidates[0])
            for key in candidates:
                p = pieces[key]
                self.assertEqual(p["kind"], "Ground unit")
                self.assertEqual(p["side"], "Axis" if r["side"] == "Axis" else "Allies")
                self.assertEqual(p["faction"], r["faction"])
                self.assertEqual(p["front"]["label"], r["label"])
        self.assertEqual(counts, {("Axis", 1): 77, ("Axis", 0): 4, ("Axis", 2): 16,
                                  ("Commonwealth", 1): 50, ("Commonwealth", 2): 3})

    def test_scenario_exceptions(self):
        by_name = {r["record"]: r for r in self.rows}
        self.assertEqual(len(by_name), 150)
        self.assertNotIn("3 CCNN Div", by_name)  # p160 note a
        self.assertEqual(by_name["250th Legion HQ"]["location"], "Tripoli")
        self.assertEqual(by_name["Benghazi Garrison"]["location"], "B4827?A4827")
        self.assertEqual(by_name["1st RTR"]["location"], "C3520")
        self.assertEqual(by_name["6th Royal Tank Regt"]["location"], "D3612")
        self.assertEqual(by_name["IX(L)"]["attached_to"], "2 Libyan Div")
        for name, arrives in [("61st Sirte Div HQ", "3/10"), ("19 Aus Bde", "2/9"),
                              ("2/2 Aus Field Arty", "1/7"), ("2/1 Aus Field Arty", "1/11"),
                              ("7th Indian Bde", "1/5"), ("Polish Bde", "3/1")]:
            self.assertEqual((by_name[name]["arrives"], by_name[name]["location"]), (arrives, "-"))
        self.assertEqual(sum(r["arrives"] != "D" for r in self.rows), 26)

    def test_truck_points(self):
        pools = list(csv.DictReader(self.output["setup-trucks.tsv"].splitlines(), delimiter="\t"))
        for side, expected in [("Axis", [55, 260, 45]), ("Commonwealth", [30, 125, 22])]:
            self.assertEqual([sum(int(r[size]) for r in pools if r["side"] == side)
                              for size in ("light", "medium", "heavy")], expected)
