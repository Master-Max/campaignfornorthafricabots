import json
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

from campaign import logs
from campaign.log_forms import catalog


class LogTests(unittest.TestCase):
    def test_catalog(self):
        forms = logs.forms()
        self.assertEqual(len(forms), 13)
        self.assertEqual(list(forms.values()), catalog()["forms"])
        self.assertEqual(
            sum(len(f["fields"]) for f in forms.values()),
            sum([144, 35, 55, 54, 84, 240, 154, 648, 675, 330, 72, 49, 44]),
        )
        for form in forms.values():
            with self.subTest(form=form["id"]):
                template = ET.parse(logs.ROOT / form["asset"])
                self.assertFalse(template.findall(".//{*}image"))
                self.assertFalse(template.findall(".//{*}path"))
                self.assertTrue(template.findall(".//{*}text"))
                self.assertTrue(template.findall(".//{*}line"))
                ids = [f["id"] for f in form["fields"]]
                self.assertEqual(len(set(ids)), len(ids))
                actual = {
                    node.attrib["id"] for node in template.findall(".//{*}rect[@id]")
                }
                self.assertEqual(set(ids), actual)
                for group in form["groups"]:
                    for row in range(1, group["rows"] + 1):
                        for col in group["columns"]:
                            self.assertIn(f"{group['id']}.{row:02}.{col}", actual)
                for field in form["fields"]:
                    x, y, w, h = field["box"]
                    self.assertTrue(0 <= x < x + w <= form["width"])
                    self.assertTrue(0 <= y < y + h <= form["height"])
                values = {
                    f["id"]: True if f["type"] == "check" else "2"
                    for f in form["fields"]
                }
                filled = logs.append(logs.new(form["id"]), actor="Test", values=values)
                svg = ET.fromstring(logs.render(filled))
                self.assertEqual(
                    {e.attrib["data-field"] for e in svg.findall(".//*[@data-field]")},
                    actual,
                )

    def test_notes_round_trip(self):
        original = logs.new("squadron")
        changed = logs.append(
            original,
            actor="Clerk",
            turn=3,
            stage="A",
            note="Wait for B & C <later>.",
            values={"sgsu_01.01.pilot": "A 1", "sgsu_01.01.ready": True},
        )
        changed = logs.append(
            changed, actor="Reviewer", note="Hold.", values={"sgsu_01.01.ready": False}
        )
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "test.json"
            logs.save(changed, path)
            saved = logs.load(path)
        self.assertEqual(original["entries"], [])
        self.assertEqual(saved, changed)
        self.assertEqual(logs.current(saved), {"sgsu_01.01.pilot": "A 1"})
        notes = " ".join(ET.fromstring(logs.render(saved)).itertext())
        self.assertIn("B & C <later>", notes)
        self.assertIn("Hold.", notes)
        self.assertIn("Turn 3", notes)
        self.assertIn("Stage A", notes)

    def test_invalid_entries(self):
        with self.assertRaises(ValueError):
            logs.new("wrong")
        for data in (
            {"unknown": 0},
            {"sgsu_01.01.fuel": "on"},
            {"sgsu_01.01.ammo": False},
        ):
            with self.assertRaises(ValueError):
                logs.append(logs.new("squadron"), actor="A", values=data)
        with self.assertRaises(ValueError):
            logs.append(logs.new("pow"), actor="", note="No actor")
        with self.assertRaises(ValueError):
            logs.append(logs.new("pow"), actor="Clerk")
        with self.assertRaises(ValueError):
            logs.append(logs.new("pow"), actor="Clerk", note="test", at="2025-05-02")

    def test_cli(self):
        def cli(*args):
            return subprocess.run(
                [sys.executable, "-m", "campaign.logs", *args],
                capture_output=True,
                text=True,
                check=True,
            ).stdout

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "sample.json"
            cli("new", "supply-dump", path)
            cli(
                "append",
                path,
                "--actor",
                "test",
                "--note",
                "Match the slip",
                "--set",
                "dumps.12.fuel=000",
            )
            self.assertEqual(
                json.loads(cli("review", path))["current"], {"dumps.12.fuel": "000"}
            )
            output = path.with_suffix(".svg")
            cli("render", path, output)
            self.assertIn("Match the slip", output.read_text())
            with self.assertRaises(subprocess.CalledProcessError):
                cli("new", "pow", path)
            self.assertEqual(logs.load(path)["form"], "supply-dump")

    def test_scan_background(self):
        example = logs.load(logs.ROOT / "data/logs/example.json")
        scan = ET.fromstring(logs.render(example, background="scan"))
        self.assertTrue(
            scan.find(".//{*}image").attrib["href"].startswith("data:image/png;base64,")
        )
        self.assertEqual(
            scan.find(".//*[@data-field='vehicles.01.location']").text, "Workshop A"
        )
        self.assertIsNotNone(scan.find(".//*[@id='ledger']"))

    def test_example(self):
        example = logs.load(logs.ROOT / "data/logs/example.json")
        self.assertEqual(logs.current(example)["vehicles.01.count"], "2")
        self.assertEqual(
            logs.render(example), (logs.ROOT / "assets/logs/example.svg").read_text()
        )
