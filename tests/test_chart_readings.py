import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path

from campaign import chart_readings as cr


class Readings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.meta, cls.charts = cr.load()

    def test_summary(self):
        result = cr.report(self.meta, self.charts)
        self.assertEqual([result[k] for k in ("charts", "rows", "cells", "notes", "disagreements")],
                         [2, 13, 39, 3, 0])

    def test_queries(self):
        def query(*args):
            return cr.report(self.meta, self.charts, *args)

        self.assertEqual(query("7.2", 3)["values"],
                         ["Commonwealth", "Game-Turns 91 thru 111 incl.", "5"])
        self.assertEqual(query("7.2")["markers"]["*"], [[4, 2], [5, 2], [6, 2]])
        self.assertEqual(query("9.4")["group_spans"], [[1, 2]])
        for row, col, literal in ((1, 2, "-"), (5, 3, "0"), (5, 2, "Battalion, HQ any attached units"),
                                  (6, 3, "½ for ea. 5 or fraction thereof†"),
                                  (7, 3, "1 for ea. 5 or fraction thereof")):
            self.assertEqual(query("9.4", row, col)["value"], literal)
        for args in (("9.40",), ("7.2", 0), ("7.2", 7), ("9.4", 1, -1), ("9.4", 2, 4)):
            with self.assertRaises(ValueError):
                query(*args)

    def test_differences(self):
        other = copy.deepcopy(self.charts)
        chart = other["9.4"]
        chart["rows"][0][1] = ""
        chart["rows"][4][2] = "?"
        chart["columns"][0] = "full"
        chart["groups"][0] += " "
        chart["title"] += "!"
        chart["notes"].pop()
        chart["uncertainties"].append("blur")
        diff = cr.compare(self.meta["charts"], self.charts, other)
        self.assertEqual({d["field"] for d in diff},
                         {"title", "groups/1", "columns/1", "notes/2", "uncertainties/1",
                          "rows/1/2", "rows/5/3"})
        self.assertIn({"chart": "9.4", "field": "rows/1/2", "a": "-", "b": ""}, diff)

    def test_structure(self):
        for change in (lambda c: c.pop("7.2"), lambda c: c["9.4"]["rows"].pop(),
                       lambda c: c["9.4"]["rows"][0].pop(),
                       lambda c: c["9.4"]["rows"][0].__setitem__(0, 0),
                       lambda c: c["9.4"].update(extra=[])):
            other = copy.deepcopy(self.charts)
            change(other)
            with self.assertRaises(ValueError):
                cr.compare(self.meta["charts"], self.charts, other)
        with self.assertRaisesRegex(ValueError, "duplicate"):
            json.loads('{"7.2":1,"7.2":2}', object_pairs_hook=cr.unique)

    def test_span_and_marker_guards(self):
        chart = self.charts["9.4"]
        spec = copy.deepcopy(self.meta["charts"]["9.4"])
        spec["group_spans"] = [[1, 4]]
        with self.assertRaisesRegex(ValueError, "group span"):
            dict(cr.fields(chart, spec))
        spec["markers"]["†"] = [[7, 3]]
        with self.assertRaisesRegex(ValueError, "marker locations"):
            cr.check_notes(chart, spec)

    def test_frozen_inputs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = Path("data/chart-readings/p097")
            folder = root / path
            shutil.copytree(cr.ROOT / path, folder)
            (root / "source").mkdir()
            pdf = root / "source/CampaignNorthAfrica.pdf"
            pdf.write_bytes(b"wrong")
            with self.assertRaisesRegex(ValueError, "supplied scan"):
                cr.load(root=root)
            pdf.unlink()
            pdf.symlink_to(cr.ROOT / "source" / pdf.name)
            a = folder / "a.json"
            original = json.loads(a.read_bytes())
            for key, value in (("page", 97.0), ("reader", "b"), ("crop_sha256", "bad"),
                               ("source_sha256", "bad")):
                a.write_text(json.dumps({**original, key: value}))
                with self.assertRaisesRegex(ValueError, "identity"):
                    cr.load(root=root)
            for reader in "ab":
                file = folder / f"{reader}.json"
                data = json.loads((cr.ROOT / path / file.name).read_bytes())
                data["charts"]["9.4"]["rows"][4][2] = "-"
                file.write_text(json.dumps(data))
                with self.assertRaisesRegex(ValueError, "rows/5/3" if reader == "a" else "digests .*a.*b.*disagreements \\[\\]"):
                    cr.load(root=root)
            (folder / "assessment.json").write_text(json.dumps({**self.meta, "clip": [19, 10, 608, 248]}))
            with self.assertRaisesRegex(ValueError, "crop digest"):
                cr.load(root=root)
