"""Check mainland join neighborhoods against the edge strips, without deriving them from q,r."""

import argparse
import json
import math
from collections import Counter, defaultdict
from pathlib import Path

import cv2
import numpy as np
import pymupdf
from PIL import Image

from campaign.map import HexMap
from campaign.seam_review import MAP, PDF, digest, sha

REPORT = MAP / "seam-topology.json"

# Assisted observations of the six columns in each pair of native strips.
# West 32,33,34 and east 01,02,03. Each run starts at 01. West 34 skips even rows.
# The last two numbers bound the enlarged northern endpoint views in scan pixels.
RUNS = {
    "AB": ((56, 56, 55), (57, 58, 58), (630, 1810)),
    "BC": ((53, 51, 51), (50, 50, 50), (1630, 2690)),
    "CD": ((42, 42, 41), (42, 41, 41), (3100, 4030)),
    "DE": ((34, 33, 33), (33, 31, 31), (4330, 5390)),
}

# Horizontal half-pitches and printed row increments. North increases the row.
STEPS = {"E": (2, 0), "NE": (1, 1), "NW": (-1, 1),
         "W": (-2, 0), "SW": (-1, -1), "SE": (1, -1)}
BACK = dict(zip(STEPS, ("W", "SW", "SE", "E", "NE", "NW")))


def check(ok, what):
    if not ok:
        raise ValueError(what)


def strip_evidence(review, directory=None):
    """Hash original rotated RGB bands, including the water beyond the last printed row."""
    check(digest(PDF) == review["pdf_sha256"], "PDF differs from seam review")
    output = {}
    with pymupdf.open(PDF) as pdf:
        for i, panel in enumerate("ABCDE"):
            page = pdf[187 + i]
            xref, = [entry[0] for entry in page.get_images()]
            data = pdf.extract_image(xref)["image"]
            pixels = cv2.imdecode(np.frombuffer(data, np.uint8), cv2.IMREAD_COLOR)
            image = np.rot90(pixels, -page.rotation // 90)
            height, width = image.shape[:2]
            for join, (_, _, (top, bottom)) in RUNS.items():
                if panel not in join:
                    continue
                west = panel == join[0]
                name = join + ("-west" if west else "-east")
                sheet = review["sheets"][name + ".png"]
                check((sheet["page"], sheet["xref"], sheet["rotation"], sheet["embedded_sha256"])
                      == (188 + i, xref, page.rotation, sha(data)), name + " source changed")
                left, right = (5630, width) if west else (0, 840)
                rgb = cv2.cvtColor(image[:, left:right], cv2.COLOR_BGR2RGB)
                box = [left, 0, right, height]
                detail = [5780, top, 6562, bottom] if west else [0, top, 596, bottom]
                crop = rgb[top:bottom, detail[0] - left:detail[2] - left]
                output[name] = dict(page=188 + i, strip=box, rgb_sha256=sha(rgb.tobytes()),
                                    north=detail, north_rgb_sha256=sha(crop.tobytes()))
                if directory:
                    Image.fromarray(rgb).save(directory / (name + ".png"))
                    Image.fromarray(crop).save(directory / (name + "-north.png"))
            del pixels, image
    return output


def footprint(join):
    """Build the independently bounded, staggered grid before consulting the atlas."""
    west, east, _ = RUNS[join]
    positions = defaultdict(list)
    for panel, first, anchor, ends in [(join[0], 32, 34, west), (join[1], 1, 1, east)]:
        for col, last in enumerate(ends, first):
            for row in range(1, last + 1, 2 if col == 34 else 1):
                x = 2 * (col - anchor) + int(row % 2 == 0)
                positions[x, row].append(f"{panel}{row:02}{col:02}")
    return positions


def spacing(board, join, offset, expected):
    """Use nominal translation only, without the stitcher's row-dependent warp."""
    centers = {}
    for key, tile in board.tiles.items():
        if key[0] in join:
            s = next(s for s in tile["scans"] if s["id"] == key)
            dx, dy = offset if key[0] == join[1] else (0, 0)
            centers[key] = s["x"] + dx, s["y"] + dy
    indexes = {key: i for i, key in enumerate(centers)}
    xy = np.array(list(centers.values()))
    shortest, longest, other = math.inf, 0, math.inf
    for key, neighbors in expected.items():
        delta = xy - centers[key]
        lengths = np.hypot(delta[:, 0], delta[:, 1])
        lengths[indexes[key]] = math.inf
        for direction, target in neighbors.items():
            index = indexes[target]
            length = lengths[index]
            shortest, longest = min(shortest, length), max(longest, length)
            # Screen y increases southward. Round to the nearest 60-degree sector.
            angle = math.atan2(-delta[index, 1], delta[index, 0])
            check(tuple(STEPS)[round(angle * 3 / math.pi) % 6] == direction,
                  f"{key} {direction} {target} in wrong scan sector")
            lengths[index] = math.inf
        other = min(other, float(lengths.min()))
    check(longest < other, f"{join} unexpected adjacent center or skipped neighbor")
    return dict(nearest_neighbor_px=round(float(shortest), 2),
                farthest_neighbor_px=round(float(longest), 2), nearest_other_px=round(other, 2))


def audit_join(board, join, registration, pairs):
    positions = footprint(join)
    labels = {pos: names[-1] for pos, names in positions.items()}
    scans = {}
    for tile in board.tiles.values():
        for s in tile["scans"]:
            name = s["id"]
            if (name[0] == join[0] and int(name[3:]) >= 32 or
                    name[0] == join[1] and int(name[3:]) <= 3):
                check(name not in scans, f"{join} duplicate scan {name}")
                scans[name] = s
    required = {name for names in positions.values() for name in names}
    check(set(scans) == required, f"{join} strip footprint differs at {sorted(required ^ scans.keys())}")
    overlaps = {tuple(names) for names in positions.values() if len(names) == 2}
    frozen = {(p["west"]["atlas_id"], p["east"]["atlas_id"]) for p in pairs}
    check(overlaps == frozen and len(pairs) == len(frozen), join + " frozen pairs")
    for pos, names in positions.items():
        owner = labels[pos]
        check(owner in board.tiles and [s["id"] for s in board.tiles[owner]["scans"]] == names,
              f"{owner} missing or duplicate center")
        for name in names:
            check(board.resolve(name) == owner and scans[name]["panel"] == name[0],
                  f"{name} incorrect panel or alias")
    controls = []
    for pair in pairs:
        entry = []
        for side in ("west", "east"):
            r = pair[side]
            s = scans[r["atlas_id"]]
            check([s["x"], s["y"]] == r["center"], r["atlas_id"] + " center changed")
            entry.extend(r["center"])
        controls.append(entry)
    check(controls == registration["controls"], join + " registration controls")
    expected, openings, crossings = {}, {}, []
    for (x, row), key in sorted(labels.items(), key=lambda item: item[1]):
        if abs(x) > 2:  # Outer columns supply the one-step context for the full side test.
            continue
        neighbors = {d: labels[x + dx, row + dy] for d, (dx, dy) in STEPS.items()
                     if (x + dx, row + dy) in labels}
        expected[key] = neighbors
        actual = board.tiles[key]["neighbors"]
        check(len(set(actual.values())) == len(actual), key + " repeated neighbor")
        check(neighbors == actual, f"{key} expected {neighbors}, found {actual}")
        for name in positions[x, row]:
            check(board.neighbors(name) == neighbors, name + " axial lookup disagrees")
        for direction, target in neighbors.items():
            check(board.tiles[target]["neighbors"].get(BACK[direction]) == key,
                  f"{key} {direction} {target} lacks reciprocal side")
            if key[0] == join[0] and target[0] == join[1]:
                crossings.append((key, direction, target))
        missing = [d for d in STEPS if d not in neighbors]
        if missing:
            openings[key] = missing
    # Look inwards as well. A distant, same-panel cell could name a seam
    # cell without appearing anywhere in that seam cell's own neighbor list.
    for source, tile in board.tiles.items():
        for d, dest in tile["neighbors"].items():
            if dest in expected:
                check(expected[dest].get(BACK.get(d)) == source,
                      f"unexpected incoming side {source} {d} {dest}")
    counts = Counter((int(k[1:3]) % 2, d) for k, d, _ in crossings)
    result = dict(west_last_rows=list(RUNS[join][0]), east_last_rows=list(RUNS[join][1]),
                  shared_centers=len(overlaps), core_centers=len(expected),
                  directed_sides=sum(map(len, expected.values())), absent_sides=openings,
                  crossing_count=len(crossings),
                  west_origin={parity: {d: counts[p, d] for d in ("E", "NE", "SE")}
                               for p, parity in enumerate(("even", "odd"))},
                  spacing=spacing(board, join, registration["offset"], expected),
                  crossings=[f"{k} {d} {n}" for k, d, n in crossings])
    return result, crossings


def audit(atlas, stitch, review):
    board = HexMap(atlas)
    registrations = {j["id"]: j for j in stitch["joins"]}
    aliases = {p["west"]["atlas_id"]: p["east"]["atlas_id"] for p in review["pairs"]}
    check(len(registrations) == len(stitch["joins"]) == len(RUNS) and set(registrations) == set(RUNS),
          "missing or duplicate registration")
    check(stitch["aliases"] == aliases, "stitch alias set differs from frozen pairs")
    joins, expected = {}, set()
    for join in RUNS:
        pairs = [p for p in review["pairs"] if p["join"] == join]
        joins[join], crossings = audit_join(board, join, registrations[join], pairs)
        expected.update(crossings)
        expected.update((n, BACK[d], k) for k, d, n in crossings)
    # Also catch stray links far outside the bands, including jumps over a panel.
    actual = {(k, d, n) for k, h in board.tiles.items() for d, n in h["neighbors"].items()
              if k[0] != n[0]}
    check(actual == expected, f"unexpected cross-panel links {sorted(actual ^ expected)}")
    return joins


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="Refresh the derived report")
    parser.add_argument("--strips", type=Path, help="Save the source strips in a new directory")
    args = parser.parse_args()
    if args.strips:
        args.strips.mkdir(parents=True, exist_ok=False)
    review = json.loads((MAP / "seam-review.json").read_text())["comparison"]
    joins = audit(json.loads((MAP / "atlas.json").read_text()),
                  json.loads((MAP / "stitch.json").read_text()), review)
    report = dict(task="S04", scope="Mainland join geometry only. No playability or gate decision.",
                  inputs={f: digest(MAP / f) for f in ("atlas.json", "stitch.json", "seam-review.json")},
                  pdf_sha256=review["pdf_sha256"], strips=strip_evidence(review, args.strips),
                  joins=joins)
    if args.write:
        REPORT.write_text(json.dumps(report, indent=2) + "\n")
    else:
        check(report == json.loads(REPORT.read_text()), "seam topology report differs")
    for name, join in joins.items():
        print(name, join["core_centers"], "centers,", join["crossing_count"], "crossings")


if __name__ == "__main__":
    main()
