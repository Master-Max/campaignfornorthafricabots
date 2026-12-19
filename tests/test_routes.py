import json
import unittest

import numpy as np

from campaign.routes import (
    ROOT,
    READINGS,
    classify,
    details,
    masks,
    pairs,
    sampler,
    score,
)


class RouteTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tiles = json.loads((ROOT / "data/map/atlas.json").read_text())["hexes"]
        cls.edges = {(a, b): panel for a, b, _, panel, _, _ in pairs(cls.tiles)}
        cls.rows = [
            json.loads(line)
            for line in (ROOT / "data/features/routes.jsonl").read_text().splitlines()
        ]

    def test_coverage(self):
        self.assertEqual(len(self.edges), 20569)
        self.assertEqual(sum(p is None for p in self.edges.values()), 92)
        seen = set()
        for r in self.rows:
            pair = r["hex"], r["to"]
            self.assertIn(pair, self.edges)
            item = (*pair, r["kind"])
            self.assertNotIn(item, seen)
            seen.add(item)
            self.assertEqual(self.edges[pair] is None, "other_page" in r)
            self.assertEqual(r["page"], 188 + "ABCDE".index(r["scan_id"][0]))
            if r["status"] == "candidate":
                self.assertGreater(r["score"], 0)
                self.assertLessEqual(r["score"], 1)
            else:
                self.assertEqual(r["status"], "observed")
                self.assertIn(r["kind"], READINGS[pair])
        for edge, readings in READINGS.items():
            for kind in readings:
                self.assertIn((*edge, kind), seen)
        self.assertEqual(
            {r["kind"] for r in self.rows},
            {
                "track",
                "road",
                "railroad",
                "unfinished_railroad",
                "unfinished_road",
                "transport_unknown",
            },
        )

    def test_legend_patterns(self):
        def detect(im):
            row = [
                None,
                None,
                "E",
                None,
                160,
                160,
                *score(masks(im), 80, 80, sampler("E")),
            ]
            details(im, row)
            return set(dict(classify(*row[-3:])))

        bg = np.full((320, 320, 3), (190, 238, 251), np.uint8)
        self.assertEqual(detect(bg), set())
        road = bg.copy()
        road[152:157] = road[164:169] = 90
        self.assertIn("road", detect(road))
        track = bg.copy()
        for i in range(0, 320, 60):
            track[155:165, i : i + 46] = 90
        self.assertIn("track", detect(track))
        rail = bg.copy()
        rail[157:163] = (185, 147, 63)
        for i in range(0, 320, 38):
            rail[145:176, i : i + 6] = (185, 147, 63)
        self.assertIn("railroad", detect(rail))
