"""The bounded GT1 host lookup follows the assessed OA and opening records."""
import csv
import json
import unittest

from campaign import tank_command_setup as setup


class TankCommandSetup(unittest.TestCase):
    def test_exact_rebuild_and_setup_joins(self):
        body = setup.build()
        self.assertEqual(body, setup.TARGET.read_text())
        rows = list(csv.DictReader(body.splitlines(), delimiter="\t"))
        self.assertEqual([r["row"] for r in rows], list(map(str, range(1, 13))))
        self.assertEqual(len({r["candidate"] for r in rows}), 12)
        self.assertEqual([r["assigned_to"] for r in rows],
                         ["-", "LTC"] + ["Aresca"] * 4 + ["LTC"] + ["Trvli"] * 5)
        with (setup.FIXTURES / "setup.tsv").open() as stream:
            opening = {r["candidates"]: r for r in csv.DictReader(stream, delimiter="\t")}
        for r in rows:
            with self.subTest(label=r["abbreviation"]):
                if r["note"] == "b" or r["code"] == "d":
                    unit = opening[r["candidate"]]
                    self.assertEqual((unit["label"], unit["side"], unit["arrives"]),
                                     (r["abbreviation"], "Axis", "D"))
                else:
                    self.assertNotIn(r["candidate"], opening)

    def test_attachment_sources(self):
        rows = {r["abbreviation"]: r for r in csv.DictReader(setup.build().splitlines(), delimiter="\t")}
        assessed = setup.ROOT / "data/external/sep1979-formations/assessment.json"
        divisions = json.loads(assessed.read_bytes())["formations"]
        for division, row_id in (("62", "sep1979-62-14"), ("63", "sep1979-63-15")):
            unit = divisions[division]["rows"][row_id]
            r = rows[unit["abbreviation"]]
            self.assertEqual([r["candidate"]], unit["candidate_ids"])
            self.assertEqual((r["note"], r["assigned_to"], r["code"], r["toe"] + " x " + r["weapon"]),
                             ("b", unit["local_oa"]["regiment"], unit["local_oa"]["id_code"],
                              unit["local_oa"]["toe"]))
        case = "4.44b Pescatori"
        pescatori = setup.chart_readings.load(case=case, verify_source=False)[1][case]
        self.assertEqual(pescatori["rows"][10][2:], ["IX(L)", "", "", "D"])
        self.assertEqual(rows["IX(L)"]["candidate"], "s02-r06-c10")
