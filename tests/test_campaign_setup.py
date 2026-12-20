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
                                  ("Commonwealth", 1): 52, ("Commonwealth", 2): 3})

    def test_c3721_battalions_keep_individual_organization_sources(self):
        here = [r for r in self.rows if r["location"] == "C3721"]
        self.assertEqual([(r["label"], r["candidates"], r["toe"], r["source"]) for r in here],
                         [("1 RNF", "s07-r06-c15", "N", "60.41+p122"),
                          ("3 RHA", "s07-r04-c08", "6 x 2-pounders", "60.41+p117")])
        chart = setup.ROOT / "data/charts/text"
        rnf = [line.split() for line in (chart / "122.txt").read_text().splitlines()
               if "1 RNF" in " ".join(line.split())]
        self.assertEqual([row[-5:] for row in rnf], [["1", "RNF", "u", "N", "D"]])
        # The opening roster retains the printed N. Code u supplies its maximum.
        codes = [line.split() for line in (chart / "133.txt").read_text().splitlines()
                 if line.split()[:1] == ["u"]]
        self.assertEqual([(row[1], row[-1]) for row in codes], [("8", "3")])

    def test_scenario_exceptions(self):
        by_name = {r["record"]: r for r in self.rows}
        self.assertEqual(len(by_name), 152)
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

    def test_september_assignments_are_not_the_three_matruh_attachments(self):
        at_matruh = [r for r in self.rows if r["location"] == "D3714"]
        self.assertEqual(len(at_matruh), 6)
        self.assertEqual({r["record"] for r in at_matruh if r["attached_to"] == "Matruh Garrison"},
                         {"1 Essex", "1st Durham Lt Inf", "1st South Stafforshires"})
        self.assertEqual([(r["record"], r["candidates"], r["arrives"], r["toe"], r["attached_to"])
                          for r in at_matruh if r["formation"] == "Matruh Garrison"],
                         [("1st Buffs", "s07-r06-c12", "D", "N", "-"),
                          ("1st Hampshire", "s07-r06-c14", "D", "N", "-")])
        chart = (setup.ROOT / "data/charts/text/122.txt").read_text()
        hq = (setup.ROOT / "data/charts/text/121.txt").read_text()
        amendments = json.loads((setup.ROOT / "data/external/sep1979-crosswalk.json").read_text())
        for changes, headquarters, units in [
                ({"entries": []}, hq, chart), (amendments, "", chart),
                (amendments, hq, chart.replace("1 Hamp", "Other")),
                (amendments, hq, chart.replace("1 Buffs", "Other"))]:
            with self.assertRaises(ValueError):
                list(setup.matruh_assignments(changes, headquarters, units))

    def test_truck_points(self):
        pools = list(csv.DictReader(self.output["setup-trucks.tsv"].splitlines(), delimiter="\t"))
        for side, expected in [("Axis", [55, 260, 45]), ("Commonwealth", [30, 125, 22])]:
            self.assertEqual([sum(int(r[size]) for r in pools if r["side"] == side)
                              for size in ("light", "medium", "heavy")], expected)
