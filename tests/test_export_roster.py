import json
import unittest

from campaign import export_roster as roster


class OpeningRoster(unittest.TestCase):
    def test_rebuild_and_opening_addresses(self):
        fixture = roster.build()
        self.assertEqual(roster.FIXTURE.read_text(), fixture)
        with (roster.ROOT / "data/semantic/hexes.jsonl").open() as stream:
            addresses = {r["id"] for r in map(json.loads, stream)}
        rows = [line.split("\t") for line in fixture.splitlines()[1:]]
        self.assertEqual(len(rows), 10)
        self.assertEqual(sum(row[4] == "D" for row in rows), 9)
        for row in rows:
            if row[4] == "D":
                self.assertIn(row[5], addresses)
            else:
                self.assertEqual(row[3:6], ["61 Srt", "3/10", "-"])

    def test_front_must_be_unique_and_unqualified(self):
        with (roster.ROOT / "data/semantic/counters.jsonl").open() as stream:
            counters = list(map(json.loads, stream))
        for label in ["61", "62", "63", "missing"]:
            with self.assertRaises(ValueError):
                roster.front(counters, label, "Axis", "Italian")
        hq = next(c for c in counters if c["id"] == "s01-r01-c17")
        for change in [dict(side="Allies"), dict(back={"label": ""}),
                       dict(face_evidence={}), dict(kind="Marker")]:
            with self.assertRaises(ValueError):
                roster.front([hq | change], "63 Cir", "Axis", "Italian")
