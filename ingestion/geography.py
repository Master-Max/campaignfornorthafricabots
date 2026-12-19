"""Rebuild headless evidence with python -m campaign.geography (no scans or graphics)."""

import csv
import json
from pathlib import Path

from campaign import export_board

ROOT = Path(__file__).resolve().parents[1]
LAYERS = {
    "points": {"village_bir", "oasis", "port", "major_city", "training_area", "airfield",
               "flying_boat_basin", "flying_boat_alighting_area"},
    "routes": {"road", "unfinished_road", "track", "railroad", "unfinished_railroad",
               "transport_unknown"},
    "relief": {"wadi"},
    "observations/landforms": {"ridge", "slope", "escarpment", "border"},
    "observations/waterways": {"wadi", "major_river", "minor_river"},
}
FILLS = {"clear", "rock_gravel", "salt_marsh", "heavy_vegetation", "rough", "mountain",
         "desert", "delta", "swamp", "coast", "sea"}


def read(path):
    return json.loads(path.read_bytes())


def tsv(rows):
    lines = []
    for row in rows:
        if any(not isinstance(x, str) or not x or any(c in x for c in "\t\n\r") for x in row):
            raise ValueError(f"invalid geography field in {row}")
        lines.append("\t".join(row) + "\n")
    return "".join(lines)


def checked_patch(cells, readings, digest):
    """Both p189 readers must positively identify every interior and internal side."""
    patch = {f"B{r}{c}" for r in range(11, 14) for c in range(19, 26)}
    sides = {(a, b) for a in patch for b in cells[a]["neighbors"].values()
             if b in patch and a < b}
    if len(sides) != 44 or any(cells[k]["terrain"] != "clear" or cells[k]["features"]
                               or cells[k]["terrain_disagreement"] for k in patch):
        raise ValueError("atlas contradicts clear patch")
    for reader, packet in zip("ab", readings, strict=True):
        if (packet["reader"], packet["page"], packet["source_sha256"]) != (reader, 189, digest):
            raise ValueError("wrong patch source")
        remaining, edges = patch.copy(), sides.copy()
        for row in packet["cells"]:
            k = row["slot"]
            if (k not in remaining or k[1:] != row["printed"] or row["terrain"].lower() != "clear"
                    or row["features"] != [] or row["uncertainties"] != []):
                raise ValueError(f"invalid clear reading at {k}")
            remaining.remove(k)
        for row in packet["sides"]:
            edge = tuple(sorted((row["a"], row["b"])))
            if edge not in edges or row["features"] != [] or row["uncertainties"] != []:
                raise ValueError(f"invalid unmarked side {edge}")
            edges.remove(edge)
        if remaining or edges:
            raise ValueError("incomplete patch")
    return patch, sides


def feature(row, layer, ref, cells, addresses):
    """Validate both canonical endpoints and the printed identifiers, including aliases."""
    a, b = row["hex"], row["to"]
    ends = [a] if b is None else [a, b]
    scans = row["scan_id"].split("/")
    if (a not in cells or (b is None) != (layer == "points")
            or (b is not None and (b not in cells or b not in cells[a]["neighbors"].values()
                                   or a not in cells[b]["neighbors"].values()))
            or [addresses.get(k) for k in scans] != ends):
        raise ValueError(f"invalid endpoints at {ref}")
    pages = list(dict.fromkeys(188 if k.startswith("M") else 188 + "ABCDE".index(k[0])
                               for k in scans))
    if pages != [row["page"]] + ([row["other_page"]] if "other_page" in row else []):
        raise ValueError(f"invalid source page at {ref}")
    if (row["kind"] not in LAYERS[layer] or row["status"] not in {"observed", "candidate", "disputed"}
            or row.get("high_side") is not None or not set(row.get("ink_faces", [])) <= set(ends)):
        raise ValueError(f"unsupported reading at {ref}")
    # No high side has been established. Preserve ink direction in the linked source.
    return a, b or "-", row["kind"], row["status"], ref


def render(root=ROOT):
    data = root / "data"
    maps = data / "map"
    # Also audits scan aliases, reciprocal links, seam support and all crossing lists.
    if export_board.render(root).encode() != (root / "engine/fixtures/board.tsv").read_bytes():
        raise ValueError("stale engine board")
    with (data / "semantic/hexes.jsonl").open(encoding="utf8") as stream:
        cells = {row["id"]: row for row in map(json.loads, stream)}
    addresses = {k: h["id"] for h in cells.values() for k in [h["id"], *h["aliases"]]}
    if (len(cells), len(addresses)) != (7079, 7170):
        raise ValueError("unexpected board or alias inventory")
    digest = read(maps / "seam-topology.json")["pdf_sha256"]
    packets = [read(maps / f"route-readings/{r}.json") for r in "ab"]
    patch, sides = checked_patch(cells, packets, digest)
    chart = read(data / "terrain-review/chart.json")
    expected = {"label": "Clear", "motorized": "2", "breakdown": "4"}
    if (chart["chart"] != "8.37" or chart["source"]["page"] != 70
            or chart["source"]["sha256"] != digest
            or any(chart["rows"]["r01"][k] != {"kind": "print", "literal": v}
                   for k, v in expected.items())):
        raise ValueError("recheck Clear costs against chart 8.37")

    terrain = [("id", "fill", "method", "western_conflict", "checked", "place", "place_flags")]
    for k, h in sorted(cells.items()):
        conflict = h["terrain_disagreement"]
        west = conflict[h["aliases"][0]] if conflict else "-"
        if (h["terrain"] not in FILLS or h["terrain_method"] not in {"visual", "inferred"}
                or (conflict and (west not in FILLS or conflict[k] != h["terrain"]))):
            raise ValueError(f"invalid fill at {k}")
        terrain.append((k, h["terrain"], h["terrain_method"], west,
                        "clear" if k in patch else "-", h["name"] or "-", ",".join(h["features"]) or "-"))

    marks = []
    seen = set()
    # Explicit allowlist excludes the relief ink search and quarantined luna-nile batch.
    counts = read(data / "features/coverage.json")["input_records"]
    for layer in LAYERS:
        path = f"data/features/{layer}.jsonl"
        lines = (root / path).read_bytes().splitlines()
        if len(lines) != counts[path]:
            raise ValueError(f"feature inventory mismatch for {path}")
        for n, raw in enumerate(lines, 1):
            item = feature(json.loads(raw), layer, f"{path}:{n}", cells, addresses)
            a, b, kind, _, ref = item
            key = (*sorted((a, b)), kind)
            if key in seen or (a in patch and (b == "-" or b in patch)):
                raise ValueError(f"duplicate or conflicting reading at {ref}")
            seen.add(key)
            marks.append(item)
    sources = ",".join(f"data/map/route-readings/{r}.json" for r in "ab")
    marks.extend((a, b, "unmarked", "checked", sources) for a, b in sides)
    boxes = [("name", "kind", "page")]
    with (data / "features/point-boxes.csv").open(encoding="utf8", newline="") as stream:
        for row in csv.DictReader(stream):
            if (row["name"] in addresses or row["kind"] not in {
                    "holding", "off_map_land", "airfield", "flying_boat_basin"}
                    or row["page"] not in {"188", "189", "190", "191", "192"}):
                raise ValueError(f"invalid box {row}")
            boxes.append((row["name"], row["kind"], row["page"]))
    if len({row[0] for row in boxes}) != len(boxes):
        raise ValueError("duplicate box")
    return {
        "geography-cells.tsv": tsv(terrain),
        "geography-marks.tsv": tsv([("hex", "to", "kind", "status", "source"), *sorted(marks)]),
        "geography-boxes.tsv": tsv(boxes),
    }


if __name__ == "__main__":
    for name, content in render().items():
        (ROOT / "engine/fixtures" / name).write_bytes(content.encode())
