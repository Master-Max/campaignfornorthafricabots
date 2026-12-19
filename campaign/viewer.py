"""Build the local-file viewer's script data without fetch or a web server."""
import json
from pathlib import Path

import numpy as np
from .atlas import COLORS


def bundle():
    def read(path):
        return json.loads(Path(path).read_text(encoding="utf8"))

    atlas = read("data/map/atlas.json")
    sheets = read("assets/tiles/index.json")
    counters = read("data/counters/index.json")
    # Relate each PDF's pixel grid to a common map plane. The printed board
    # is slightly skewed. Use every mainland scan for a least-squares fit.
    for i, panel in enumerate(sheets["panels"]):
        points = np.array([
            [t["q"] + t["r"]/2 - 33*i, t["r"], 1, s["x"], s["y"]]
            for t in atlas["hexes"] if not t.get("synthetic_id")
            for s in t["scans"] if s["panel"] == panel["panel"]
        ])
        transform = np.linalg.lstsq(points[:, :3], points[:, 3:], rcond=None)[0]
        panel["transform"] = transform.round(5).tolist()
    for counter in counters["counters"]:
        for face in ("front", "back"):
            if counter.get(face):
                counter[face].pop("bounds_px", None)
    return dict(atlas=atlas, sheets=sheets, counters=counters, colors=COLORS)


if __name__ == "__main__":
    payload = json.dumps(bundle(), ensure_ascii=True, separators=(",", ":"))
    Path("viewer/data.js").write_text("const archive=" + payload + ";\n", encoding="utf8")
