"""The campaign namespace spans three source areas, each with a single owner."""

from importlib.util import find_spec
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class LayoutTests(unittest.TestCase):
    def test_module_ownership(self):
        # A duplicate filename would silently hide the later module on __path__.
        for area in ("game", "ingestion", "visualization"):
            for module in (ROOT / area).glob("*.py"):
                with self.subTest(module=module):
                    spec = find_spec(f"campaign.{module.stem}")
                    self.assertIsNotNone(spec)
                    self.assertEqual(Path(spec.origin), module)

    def test_data_only_checkout(self):
        # Run without site packages, environment overrides or the original checkout.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in ("campaign", "game"):
                (root / name).mkdir()
                for module in (ROOT / name).glob("*.py"):
                    shutil.copyfile(module, root / name / module.name)
            shutil.copytree(ROOT / "data", root / "data", ignore=shutil.ignore_patterns("ocr", "semantic"))
            subprocess.run(
                [sys.executable, "-I", "-S", "-c", """
import sys
sys.path.insert(0, ".")
from campaign import counter_records, hex_records, logs, lookup, map

counter_records.build()
hex_records.build()

for kind, key, expected in [
    ("rule", "52.6", "rule-52-6"),
    ("counter", "s01-r01-c01", "s01-r01-c01"),
    ("hex", "A0134", "B0101"),
    ("log", "supply-dump", "supply-dump"),
]:
    assert lookup.lookup(kind, key)["results"][0]["id"] == expected
board = map.load_map("data/map/atlas.json")
assert board.resolve("A0134") == "B0101"
assert logs.current(logs.load("data/logs/example.json"))["vehicles.01.count"] == "2"
"""],
                cwd=root,
                check=True,
            )
            for filename in ("counters.jsonl", "hexes.jsonl"):
                path = Path("data/semantic") / filename
                self.assertEqual((root / path).read_bytes(), (ROOT / path).read_bytes())
