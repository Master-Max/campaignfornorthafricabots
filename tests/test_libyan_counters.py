"""Check the S06 packet against its two readers, the archive and the §64 opening."""

import hashlib
import json
import unittest
from pathlib import Path

from PIL import Image

from campaign import chart_readings


ROOT = Path(__file__).resolve().parents[1]
PACKET = ROOT / "data/counters/readings/s02-libyan"
ATLAS = "assets/counters/s02.webp"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def by_id(records):
    return {record["id"]: record for record in records}


class LibyanCounters(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.assessment = json.loads((PACKET / "assessment.json").read_text())
        cls.manifest = json.loads((PACKET / "manifest.json").read_text())
        cls.readers = [json.loads((PACKET / f"{name}.json").read_text()) for name in "ab"]
        cls.division = cls.assessment["pescatori"]
        cls.tank = cls.division["catalog_only"]
        cls.sibille = cls.assessment["sibille_comparison"]
        cls.links = cls.division["paired"] + [cls.sibille]
        cls.catalog = by_id(map(json.loads, (ROOT / "data/semantic/counters.jsonl").read_text().splitlines()))

    def test_frozen_sources(self):
        sha = digest(PACKET / "manifest.json")
        self.assertEqual(sha, "653efb097726356a78a5ad689666a47d29cf7a3d971f2fc6fe0779bd0c4be414")
        self.assertEqual(sha, self.assessment["manifest_sha256"])
        for name, reader in zip("ab", self.readers):
            self.assertEqual(reader["reader"], name)
            self.assertEqual(reader["manifest_sha256"], sha)
            self.assertEqual(digest(PACKET / f"{name}.json"), self.assessment["readers"][name])
        for source, name in (("source/CampaignNorthAfrica.pdf", "pdf"),
                             ("data/counters/index.json", "index"), (ATLAS, "atlas")):
            self.assertEqual(digest(ROOT / source), self.manifest[f"{name}_sha256"])

    def test_registered_positions(self):
        index = by_id(json.loads((ROOT / "data/counters/index.json").read_text())["counters"])
        expected = [f"s02-r{r:02}-c{c:02}" for r, cols in
                    [(2, [6]), (3, range(5, 11)), (4, range(1, 5))] for c in cols]
        for packet in [self.manifest, *self.readers]:
            self.assertEqual([face["id"] for face in packet["faces"]], expected)
        self.assertCountEqual([link["id"] for link in self.links], expected)
        self.assertNotIn(self.tank["id"], expected)
        self.assertEqual(self.tank["id"], "s02-r06-c10")
        with Image.open(ROOT / ATLAS) as atlas:
            for face in self.manifest["faces"]:
                pos = index[face["id"]]
                r, c = pos["row"], pos["column"]
                self.assertEqual(pos["id"], f"s02-r{r:02}-c{c:02}")
                self.assertIsNone(face["back"])
                self.assertEqual(face["native"]["bounds_px"], pos["front"]["bounds_px"])
                self.assertEqual(pos["front"]["atlas"], ATLAS)
                x, y = pos["front"]["x"], pos["front"]["y"]
                self.assertEqual((x, y), (192 * (c - 1), 192 * (r - 1)))
                box = face["front"]["bounds_px"]
                self.assertEqual(box, [x, y, x + 192, y + 192])
                rgb = atlas.crop(box).convert("RGB").tobytes()
                self.assertEqual(hashlib.sha256(rgb).hexdigest(), face["front"]["rgb_sha256"])
                left = (153 if r == 2 else 149) + 106 * (c - 1)
                top = {2: 1976, 3: 2136, 4: 2240}[r]
                self.assertEqual(face["guide"]["bounds_px"], [left, top, left + 106, top + 104])
        for link in self.links + [self.tank]:
            piece = self.catalog[link["id"]]
            self.assertEqual(piece["front"], {"page": 182, "label": link["designation"]})
            self.assertEqual((piece["guide_page"], piece["side"], piece["faction"]), (91, "Axis", "Italian"))
            self.assertIsNone(piece["back"])
            self.assertIsNone(index[link["id"]]["back"])

    def test_every_reader_difference(self):
        a, b = (by_id(reader["faces"]) for reader in self.readers)
        compared = self.assessment["comparison"]
        expected = {}
        for diff in compared["differences"]:
            for key in a if diff["ids"] == "all" else diff["ids"]:
                for source in diff["sources"]:
                    expected[key, source, diff["field"]] = (diff["a"], diff["b"])
        fields = {}
        for key in a:
            for source in ("front", "guide"):
                left, right = a[key][source], b[key][source]
                self.assertEqual(left.keys(), right.keys())
                for field in left:
                    fields[key, source, field] = (left[field], right[field])
            for reading in (a[key], b[key]):
                for field, value in reading["front"].items():
                    if field not in ("ink_and_field", "stripe"):
                        self.assertEqual(value, reading["guide"][field])
                self.assertEqual(reading["guide"]["stripe"], "")
        actual = {k: v for k, v in fields.items() if v[0] != v[1]}
        self.assertEqual(actual, expected)
        self.assertEqual((len(a), len(fields), len(fields) - len(actual)),
                         (compared["positions"], compared["fields_compared"], compared["exact_matches"]))

    def test_printed_roles_and_competing_labels(self):
        candidates = {key for key, piece in self.catalog.items() if piece["front"]["label"] == "2 Libyan"}
        self.assertEqual(candidates, {"s02-r02-c06", "s02-r03-c05", "s02-r04-c04"})
        for reader in self.readers:
            faces = by_id(reader["faces"])
            for link in self.links:
                front = faces[link["id"]]["front"]
                self.assertEqual(front["designation"], link["designation"])
                code = link["code"]
                marks = {"b": ("XX", "(5)", "E"), "h": ("III", "(2)", ""),
                         "x": ("II", "1", ""), "jj": ("III", "1", "")}
                self.assertEqual((front["size_marks"], front["left_value"], front["upper_left"]), marks[code])
                self.assertEqual(bool(front["stripe"]), code in ("b", "h"))
                self.assertEqual(front["symbol"], "rectangle with central dot" if code == "jj"
                                 else "rectangle with diagonal cross")
                if code == "b":
                    self.assertIn(front["lower_line"], ("–", "—"))
                else:
                    self.assertEqual(front["lower_line"], link.get("assigned_to_designation", "2 Libyan"))

    def test_oa_rows_and_direct_assignment(self):
        basis = self.assessment["basis"]
        meta, charts = chart_readings.load(self.division["page"], verify_source=False)
        self.assertEqual(meta["source_sha256"], self.manifest["pdf_sha256"])
        self.assertEqual(meta["assessment"], basis["pescatori"])
        chart = charts[basis["oa"] + " Pescatori"]
        parents = {}
        for row, (link, cells) in enumerate(zip(self.division["paired"] + [self.tank], chart["rows"], strict=True), 1):
            note, unit, label, code, toe, arrives = cells
            self.assertEqual((link["row"], link["designation"], link["code"], arrives), (str(row), label, code, "D"))
            depth = len(unit) - len(unit.lstrip())
            if note == "a":
                self.assertEqual((link["note"], link["toe"], toe, code), ("a", "", "", ""))
                self.assertEqual(link["attached_to"], parents[0])
                self.assertNotIn("assigned_to", link)
            else:
                self.assertEqual(link["assigned_to"], parents.get(depth - 1))
            parents[depth] = link["id"]
        vi = self.division["paired"][3]
        self.assertEqual((vi["id"], vi["designation"], vi["assigned_to"]), ("s02-r03-c09", "VI/3L", "s02-r03-c06"))

    def test_setup_and_other_sheets(self):
        setup = (ROOT / self.assessment["basis"]["setup"]).read_text().splitlines()
        for sheet, division in ((self.division, "2 Libyan"), (self.sibille, "1 Libyan")):
            self.assertTrue(setup[sheet["setup_line"] - 1].startswith(f'{sheet["setup_hex"]}: {division} Div'))
        self.assertEqual((self.division["setup_hex"], self.sibille["setup_hex"]), ("C3920", "C4020"))
        sibille = self.sibille
        first = (ROOT / sibille["source"]).read_text().splitlines()
        self.assertEqual(sibille["row"], "6")
        self.assertEqual(sibille["line"], 28 + int(sibille["row"]))
        self.assertIn(f'2nd Libyan Regt HQ {sibille["designation"]} {sibille["code"]}', " ".join(first[sibille["line"] - 1].split()))
        self.assertEqual(sibille["assigned_to_designation"], "1 Libyan")
        tank = self.tank
        self.assertIn("Att: IX(L) [T; Tvl/LTC]", setup[self.division["setup_line"] - 1])
        self.assertIn(f'Bardia ({tank["detached_from_hex"]}): Trivoli Regt (T; LTC; Det: II(M) and IX(L))',
                      setup[tank["detachment_line"] - 1])
        oa = tank["assigned_oa"]
        ltc = [" ".join(line.split()) for line in (ROOT / oa["source"]).read_text().splitlines()]
        self.assertIn(oa["formation"], ltc[0])
        self.assertEqual((oa["parent_row"], oa["row"]), ("7", "8"))
        self.assertEqual(oa["line"], 3 + int(oa["row"]))
        self.assertIn(f'Regt HQ {oa["parent"]} ', ltc[2 + int(oa["parent_row"])])
        self.assertEqual((oa["parent"], oa["note"], oa["code"]), ("Trvli", "b", "k"))
        self.assertEqual(ltc[oa["line"] - 1], f'{oa["note"]} IX(L) Tank Bn {tank["designation"]} {oa["code"]} 9x CV33 D')
