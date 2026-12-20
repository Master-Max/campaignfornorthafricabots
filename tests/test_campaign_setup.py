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
        self.assertEqual(counts, {("Axis", 1): 87, ("Axis", 0): 4, ("Axis", 2): 15,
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
        self.assertEqual(len(by_name), 161)
        self.assertNotIn("3 CCNN Div", by_name)  # p160 note a
        self.assertEqual(by_name["250th Legion HQ"]["location"], "Tripoli")
        self.assertEqual(by_name["Benghazi Garrison"]["location"], "B4827?A4827")
        self.assertEqual(by_name["1st RTR"]["location"], "C3520")
        self.assertEqual(by_name["6th Royal Tank Regt"]["location"], "D3612")
        self.assertNotIn("2 Libyan Div", by_name)
        self.assertEqual(by_name["IX(L)"]["attached_to"], "2nd Libyan Infantry HQᴱ")
        for name, arrives in [("61st Sirte Div HQ", "3/10"), ("19 Aus Bde", "2/9"),
                              ("2/2 Aus Field Arty", "1/7"), ("2/1 Aus Field Arty", "1/11"),
                              ("7th Indian Bde", "1/5"), ("Polish Bde", "3/1")]:
            self.assertEqual((by_name[name]["arrives"], by_name[name]["location"]), (arrives, "-"))
        self.assertEqual(sum(r["arrives"] != "D" for r in self.rows), 26)

    def test_c3920_direct_parents_fronts_and_strength(self):
        here = [r for r in self.rows if r["location"] == "C3920"]
        self.assertEqual(len(here), 11)
        self.assertTrue(all((r["side"], r["arrives"]) == ("Axis", "D") for r in here))
        self.assertTrue(all((r["code"], r["deployed_toe"]) == ("-", "-")
                            for r in self.rows if r["location"] != "C3920"))
        hq, third, fourth = here[0]["record"], here[1]["record"], here[5]["record"]
        for i, (r, expected) in enumerate(zip(here[:10], [
                ("s02-r03-c05", "2 Libyan", "b", "-", "N", "1"),
                ("s02-r03-c06", "3 Libyan", "h", hq, "1 × 65/17", "1"),
                ("s02-r03-c08", "II/3L", "x", third, "N", "5"),
                ("s02-r03-c09", "VI/3L", "x", third, "N", "5"),
                ("s02-r03-c10", "VII/3L", "x", third, "N", "5"),
                ("s02-r03-c07", "4 Libyan", "h", hq, "1 × 65/17 Gun", "1"),
                ("s02-r04-c01", "XIV/4L", "x", fourth, "N", "5"),
                ("s02-r04-c02", "XV/4L", "x", fourth, "N", "5"),
                ("s02-r04-c03", "XVI/4L", "x", fourth, "N", "5"),
                ("s02-r04-c04", "2 Libyan", "jj", hq, "9 × 75/27 Gun, 3 × 100/17 Howitzer", "12"),
        ], strict=True), 1):
            self.assertEqual(tuple(r[k] for k in ("candidates", "label", "code", "formation",
                                                  "toe", "deployed_toe")), expected)
            self.assertEqual(r["attached_to"], r["formation"])
            self.assertEqual(r["source"], f"60.31+p148-r{i}+s02-libyan+p{170 if i == 10 else 169}")
        tank = here[-1]
        self.assertEqual([r for r in self.rows if r["label"] == "IX(L)"], [tank])
        self.assertEqual((tank["candidates"], tank["formation"], tank["attached_to"], tank["code"],
                          tank["toe"], tank["deployed_toe"], tank["source"]),
                         ("s02-r06-c10", "Trvli/LTC", hq, "k", "9 x CV33", "9",
                          "60.31+p148-r11+p149-L11+catalog+p169"))

    def test_c3920_requires_both_setup_entries_and_the_separate_tank_oa(self):
        scenario = (setup.ROOT / "data/rules/scenarios.txt").read_text()
        ltc = (setup.ROOT / "data/charts/text/149.txt").read_text()
        for text, chart in [(scenario.replace("Tvl/LTC", "-"), ltc),
                            (scenario.replace("Det: II(M) and IX(L)", "-"), ltc),
                            (scenario, ltc.replace("Trvli", "Aresca")),
                            (scenario, ltc.replace("9x  CV33", "8x  CV33"))]:
            with self.assertRaises(ValueError):
                list(setup.pescatori(text, chart))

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
        self.assertEqual([(r["side"], r["light"], r["medium"], r["heavy"])
                          for r in pools if r["location"] == "C3920"], [("Axis", "15", "15", "0")])
        for side, expected in [("Axis", [55, 260, 45]), ("Commonwealth", [30, 125, 22])]:
            self.assertEqual([sum(int(r[size]) for r in pools if r["side"] == side)
                              for size in ("light", "medium", "heavy")], expected)
