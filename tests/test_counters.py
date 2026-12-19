import json
from base64 import b64decode
from io import BytesIO
import tempfile
import unittest
import xml.etree.ElementTree as ET
from collections import Counter
from pathlib import Path

from PIL import Image

from campaign.counters import GridRegion, Unit, counter_svg
from campaign.counters_export import ROOT, export
from campaign.counters_tags import ground_labels, metadata, reverse_label


class CounterArchiveTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.index = json.loads((ROOT / "data/counters/index.json").read_text())
        cls.items = {item["id"]: item for item in cls.index["counters"]}

    def test_inventory(self):
        self.assertEqual(len(self.index["counters"]), 1800)
        self.assertEqual(len(self.items), 1800)
        self.assertEqual(
            Counter(i["section"] for i in self.items.values()),
            {i: 200 for i in range(1, 10)},
        )
        self.assertEqual(sum(i["back"] is not None for i in self.items.values()), 200)
        self.assertEqual(len(self.index["source_sha256"]), 64)

    def test_bounds_and_atlases(self):
        groups = {}
        for key, counter in self.items.items():
            s, r, c = (counter[k] for k in ("section", "row", "column"))
            self.assertEqual(key, f"s{s:02}-r{r:02}-c{c:02}")
            self.assertEqual(counter["back"] is not None, s == 9)
            for side in ("front", "back"):
                face = counter[side]
                if face is None:
                    continue
                page = face["page"]
                self.assertEqual(page, 187 if side == "back" else 182 + (s - 1) // 2)
                left, top, right, bottom = face["bounds_px"]
                self.assertTrue(0 <= left < right <= 4400)
                self.assertTrue(0 <= top < bottom <= (3400 if s == 9 else 6800))
                self.assertTrue(
                    170 <= right - left <= 210 and 170 <= bottom - top <= 210
                )
                self.assertEqual(left < 2200, c <= 10 if side == "front" else c > 10)
                self.assertEqual((face["x"], face["y"]), ((c - 1) * 192, (r - 1) * 192))
                groups.setdefault(face["atlas"], set()).add(key)
        self.assertEqual(len(groups), 10)
        for name, expected in groups.items():
            path = ROOT / name
            with Image.open(path) as image:
                self.assertEqual(image.size, (3840, 1920))
            svg = ET.parse(path.with_suffix(".svg"))
            self.assertEqual(
                {g.attrib["id"] for g in svg.findall(".//{*}g[@id]")}, expected
            )
            self.assertFalse(svg.findall(".//{*}path"))
            [source] = svg.findall(".//{*}image")
            self.assertEqual(source.get("href"), path.name)
            for g in svg.findall(".//{*}g[@id]"):
                row = self.items[g.get("id")]
                side = row["back"] if path.stem.endswith("-back") else row["front"]
                self.assertEqual(g.find("{*}svg").get("viewBox"), f"{side['x']} {side['y']} 192 192")
                self.assertEqual(g.find(".//{*}use").get("href"), "#" + source.get("id"))
                self.assertEqual(g.findtext("{*}title"), side.get("label", row["label"]))

    def test_tags(self):
        self.assertEqual(
            self.index["semantic_confidence"],
            {"side": "high", "faction": "medium", "label": "medium", "kind": "medium"},
        )
        self.assertEqual(self.index["confidence"]["kind"], "inferred")
        self.assertEqual(self.index["confidence"]["label"], "manual reading")
        self.assertEqual(len(ground_labels()), 1021)
        for obj in self.items.values():
            s, r, c = obj["section"], obj["row"], obj["column"]
            self.assertTrue(obj["label"])
            for key, value in metadata(s, r, c).items():
                self.assertEqual(obj[key], value)
            if s == 9:
                self.assertEqual(
                    obj["back"]["label"], reverse_label(r, c, obj["label"])
                )
        self.assertEqual(self.items["s01-r01-c01"]["label"], "16 Pist")
        self.assertEqual(self.items["s04-r06-c11"]["label"], "Rommel")
        self.assertEqual(self.items["s09-r03-c01"]["back"]["label"], "Prison guard 1")
        self.assertEqual(self.items["s09-r10-c04"]["back"]["label"], "POW 16")
        self.assertEqual(self.items["s09-r01-c11"]["back"]["label"], "Contact")
        self.assertEqual(self.items["s09-r04-c02"]["back"]["label"], "Blank")

    def test_export(self):
        with tempfile.TemporaryDirectory() as directory:
            svg = Path(directory) / "face.svg"
            png = svg.with_suffix(".png")
            export("s09-r01-c11", svg, back=True)
            self.assertEqual(ET.parse(svg).findtext("{*}title"), "Contact")
            uri = ET.parse(svg).find("{*}image").get("href")
            with Image.open(BytesIO(b64decode(uri.split(",", 1)[1]))) as crop:
                with Image.open(ROOT / "assets/counters/s09-back.webp") as source:
                    self.assertEqual(crop.tobytes(), source.crop((1920, 0, 2112, 192)).tobytes())
            export("s01-r01-c01", png)
            with Image.open(png) as image:
                self.assertEqual(image.size, (192, 192))
            with self.assertRaises(ValueError):
                export("s01-r01-c01", svg, back=True)

    def test_custom_grid_and_editable_symbol(self):
        grid = GridRegion("test", (0, 0, 12, 12), 2, 2, 2, 2)
        self.assertEqual(list(grid.cells())[-1], (2, 2, (7, 7, 12, 12)))
        self.assertIn("A &amp; B", counter_svg(Unit("a", "infantry", "A & B")))
