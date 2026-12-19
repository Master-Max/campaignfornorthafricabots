"""Rebuild headless evidence with python -m campaign.geography (no scans or graphics)."""

import csv
import hashlib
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


HALFAYA = "data/map/halfaya-readings/assessment.json"


def compare_halfaya(cells, packets, digest):
    """Compare by geometry, not row order, legibility or inferred atlas color."""
    slots = {f"C{r}{c}" for r in range(37, 42) for c in range(18, 23)}
    edges = {(a, b) for a in slots for b in cells[a]["neighbors"].values()
             if b in slots and a < b}
    indexed = []
    for reader, packet in zip("ab", packets, strict=True):
        by_cell = {x["slot"]: x for x in packet["cells"]}
        by_edge = {tuple(sorted((x["a"], x["b"]))): x for x in packet["sides"]}
        if ((packet["reader"], packet["page"], packet["source_sha256"]) != (reader, 190, digest)
                or len(packet["cells"]) != 25 or len(packet["sides"]) != 56
                or by_cell.keys() != slots or by_edge.keys() != edges):
            raise ValueError("wrong or incomplete Halfaya packet")
        indexed.append((by_cell, by_edge))
    (ca, sa), (cb, sb) = indexed
    interiors, crossings = {}, {}
    for k in sorted(slots):
        a, b = ca[k], cb[k]
        fill = a["terrain"].lower()
        # A inventories points. B also inventories transport ink inside the cell.
        points = sorted(a["features"])
        ink = sorted(set(b["features"]) - set(points))
        if (fill != b["terrain"].lower() or fill not in {"clear", "coast", "sea"}
                or not set(points) <= {"port", "village_bir"}
                or not set(ink) <= LAYERS["routes"] or not set(points) <= set(b["features"])
                or any(x["printed"] != k[1:] and not x["uncertainties"] for x in (a, b))):
            raise ValueError(f"recheck Halfaya interior {k}")
        interiors[k] = dict(fill=fill, points=points, transport=ink,
                            printed=[a["printed"], b["printed"]])
    for edge in sorted(edges):
        a, b = sa[edge], sb[edge]
        high = a.get("high_side")
        common = set(a["features"]) & set(b["features"])
        marks = set(a["features"]) | set(b["features"])
        if (high != b.get("high_side") or
                (marks & {"slope", "escarpment"} and
                 (high not in edge or {high, b.get("ink_face")} != set(edge)))):
            raise ValueError(f"recheck elevation {edge}")
        uncertain = bool(a["uncertainties"] or b["uncertainties"] or common != marks)
        if uncertain and not marks:
            # Both describe the same vertex ambiguity, neither asserts absence.
            marks.add("possible_track")
        route = "unsupported"
        # Frozen B questions only the separate C3920 branch. Require its
        # exact note and paired through-track evidence before pricing §8.33.
        branch_only = (
            edge == ("C4019", "C4020") and high is None
            and common == marks == {"track", "unfinished_railroad"}
            and a["uncertainties"] == []
            and b["uncertainties"] == [
                "The listed track runs from C4019 toward Fort Capuzzo. Whether the "
                "separate C3920 branch also clips this side at the vertex is unknown."
            ]
        )
        if (not uncertain or branch_only) and all(interiors[k]["fill"] == "clear" for k in edge):
            if not marks:
                route = "unmarked"
            elif marks in ({"track"}, {"track", "unfinished_railroad"}, {"road"}):
                route = "road" if "road" in marks else "track"
                if not all(route in interiors[k]["transport"] for k in edge):
                    raise ValueError(f"disconnected route {edge}")
        crossings["/".join(edge)] = dict(marks=sorted(marks), high_side=high,
                                          uncertain=uncertain, route=route)
    return interiors, crossings


def halfaya(root, cells, digest):
    assessment = read(root / HALFAYA)
    packets = []
    for reader in "ab":
        raw = (root / HALFAYA).with_name(f"{reader}.json").read_bytes()
        if hashlib.sha256(raw).hexdigest() != assessment["inputs"][reader]["sha256"]:
            raise ValueError("changed frozen Halfaya input")
        packets.append(json.loads(raw))
    interiors, crossings = compare_halfaya(cells, packets, digest)
    if interiors != assessment["cells"] or crossings != assessment["sides"]:
        raise ValueError("stale Halfaya assessment")
    return interiors, crossings


def check_transport(chart, addenda):
    rows = chart["rows"]
    for key, label, cp, bp in [("r13", "Road", "1/2[6]", "1/2[6]"),
                               ("r14", "Track", "1[8]", "-[8]")]:
        if [rows[key][k]["literal"] for k in ("label", "motorized", "breakdown")] != [label, cp, bp]:
            raise ValueError(f"recheck chart 8.37 {label}")
    half = "Halves all terrain feature entry costs and all hex/hexside Breakdown Point values"
    if (rows["r11"]["nonmotorized"]["literal"] != "Same as terrain in hex for all purposes"
            or any(rows["r11"][k].get("from") != "r11.nonmotorized" for k in ("motorized", "breakdown"))
            or not chart["notes"]["8"]["text"].startswith(half)
            or not any(x["id"] == "sep1979-021" and x["locator"] == "8.37"
                       and "half terrain cost instead of 1 CP" in x["print_summary"]
                       for x in addenda["entries"])):
        raise ValueError("recheck §8.37 village or amended track costs")


def amended_escarpment(cells, addenda):
    """September 001 adds the side, without specifying the high endpoint."""
    matches = [row for row in addenda["entries"] if row["id"] == "sep1979-001"]
    a, b = "D2228", "D2328"
    if (len(matches) != 1 or matches[0]["locator"] != 'Map "D": Hexside 2228/2328'
            or matches[0]["designation"] != "map"
            or matches[0]["print_summary"] != "Escarpment at the named side."
            or b not in cells[a]["neighbors"].values() or a not in cells[b]["neighbors"].values()):
        raise ValueError("recheck September 001 escarpment")
    return a, b, "escarpment", "amended", "data/external/sep1979-crosswalk.json:sep1979-001"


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

    addenda = read(data / "external/sep1979-crosswalk.json")
    check_transport(chart, addenda)
    interiors, crossings = halfaya(root, cells, digest)
    terrain = [("id", "fill", "method", "western_conflict", "checked", "place", "place_flags")]
    for k, h in sorted(cells.items()):
        conflict = h["terrain_disagreement"]
        west = conflict[h["aliases"][0]] if conflict else "-"
        if (h["terrain"] not in FILLS or h["terrain_method"] not in {"visual", "inferred"}
                or (conflict and (west not in FILLS or conflict[k] != h["terrain"]))):
            raise ValueError(f"invalid fill at {k}")
        checked = interiors[k]["fill"] if k in interiors else "clear" if k in patch else "-"
        terrain.append((k, h["terrain"], h["terrain_method"], west,
                        checked, h["name"] or "-", ",".join(h["features"]) or "-"))

    marks = []
    seen = {}
    # Explicit allowlist excludes the relief ink search and quarantined luna-nile batch.
    counts = read(data / "features/coverage.json")["input_records"]
    for layer in LAYERS:
        path = f"data/features/{layer}.jsonl"
        lines = (root / path).read_bytes().splitlines()
        if len(lines) != counts[path]:
            raise ValueError(f"feature inventory mismatch for {path}")
        for n, raw in enumerate(lines, 1):
            item = feature(json.loads(raw), layer, f"{path}:{n}", cells, addresses)
            a, b, kind, status, ref = item
            prior = seen.setdefault(tuple(sorted((a, b))), {})
            if kind in prior or (a in patch and (b == "-" or b in patch)):
                raise ValueError(f"duplicate or conflicting reading at {ref}")
            prior[kind] = status
            marks.append(item)
    amendment = amended_escarpment(cells, addenda)
    if amendment[:2] in seen:
        raise ValueError("reconcile new D2228/D2328 readings with September 001")
    marks.append(amendment)
    sources = ",".join(f"data/map/route-readings/{r}.json" for r in "ab")
    marks.extend((a, b, "unmarked", "checked", sources) for a, b in sides)
    for k, interior in interiors.items():
        if set(seen.get(("-", k), {})) != set(interior["points"]):
            raise ValueError(f"recheck point inventory {k}")
    paired = [("hex", "to", "marks", "high_side", "uncertain", "route")]
    for key, reading in crossings.items():
        a, b = key.split("/")
        previous = seen.get((a, b), {}).copy()
        # The p190 double solid line supersedes the automated unfinished-road guess.
        if reading["route"] == "road" and previous.get("unfinished_road") == "candidate":
            del previous["unfinished_road"]
        if reading["route"] != "unsupported" and previous.keys() - set(reading["marks"]):
            raise ValueError(f"conflicting Halfaya evidence {key}")
        if reading["route"] == "unmarked":
            marks.append((a, b, "unmarked", "checked", HALFAYA))
        else:
            paired.append((a, b, ",".join(reading["marks"]), reading["high_side"] or "-",
                           "yes" if reading["uncertain"] else "no", reading["route"]))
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
        "geography-halfaya.tsv": tsv(paired),
        "geography-boxes.tsv": tsv(boxes),
    }


if __name__ == "__main__":
    for name, content in render().items():
        (ROOT / "engine/fixtures" / name).write_bytes(content.encode())
