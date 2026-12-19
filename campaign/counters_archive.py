"""Build the nine counter atlases from the supplied 400 dpi color scans."""

import argparse
import hashlib
import io
import itertools
import json
from pathlib import Path

import cv2
import numpy as np
import pymupdf
from PIL import Image

from .counters_tags import metadata, reverse_label
from .counters_vector import svg_sheet, trace

TILE = 192
# Native pixel coordinates. Each section has two blocks of five double rows.
# For each strip, x at left and right (minus 2000), and mean top y.
# The card stock is distorted, so each strip gets a separate fit.
STRIPS = [
    (
        [(67, 74, 201), (59, 68, 701), (55, 70, 1202), (57, 72, 1703), (67, 74, 2203)],
        [
            (2275, 2267, 201),
            (2269, 2265, 703),
            (2276, 2268, 1200),
            (2275, 2274, 1702),
            (2277, 2269, 2203),
        ],
    ),
    (
        [
            (58, 71, 3004),
            (58, 72, 3505),
            (61, 72, 4008),
            (68, 74, 4508),
            (79, 82, 5007),
        ],
        [
            (2276, 2270, 3004),
            (2273, 2273, 3504),
            (2276, 2275, 4007),
            (2277, 2276, 4506),
            (2279, 2279, 5004),
        ],
    ),
    (
        [(90, 91, 201), (78, 87, 701), (76, 91, 1203), (78, 94, 1703), (89, 96, 2204)],
        [
            (2294, 2287, 200),
            (2288, 2284, 701),
            (2295, 2289, 1199),
            (2295, 2295, 1699),
            (2297, 2289, 2201),
        ],
    ),
    (
        [
            (80, 90, 3005),
            (82, 90, 3505),
            (84, 93, 4009),
            (94, 96, 4508),
            (102, 104, 5007),
        ],
        [
            (2296, 2292, 3001),
            (2293, 2295, 3502),
            (2298, 2297, 4005),
            (2300, 2297, 4504),
            (2304, 2303, 5001),
        ],
    ),
    (
        [(85, 89, 200), (74, 82, 701), (73, 88, 1202), (76, 91, 1702), (85, 93, 2201)],
        [
            (2292, 2286, 199),
            (2288, 2285, 700),
            (2294, 2288, 1199),
            (2294, 2294, 1698),
            (2296, 2289, 2201),
        ],
    ),
    (
        [
            (80, 88, 3004),
            (83, 90, 3505),
            (84, 91, 4008),
            (91, 93, 4508),
            (99, 103, 5008),
        ],
        [
            (2296, 2293, 3002),
            (2291, 2294, 3502),
            (2298, 2296, 4005),
            (2299, 2298, 4503),
            (2303, 2302, 5002),
        ],
    ),
    (
        [(64, 68, 207), (56, 63, 708), (52, 68, 1209), (56, 71, 1709), (66, 75, 2209)],
        [
            (2270, 2265, 203),
            (2267, 2265, 705),
            (2273, 2269, 1204),
            (2274, 2275, 1703),
            (2278, 2272, 2204),
        ],
    ),
    (
        [
            (60, 72, 3012),
            (61, 74, 3513),
            (67, 76, 4016),
            (73, 79, 4514),
            (85, 91, 5016),
        ],
        [
            (2279, 2276, 3004),
            (2276, 2280, 3506),
            (2282, 2283, 4007),
            (2285, 2285, 4507),
            (2290, 2290, 5005),
        ],
    ),
    (
        [
            (105, 98, 200),
            (104, 99, 698),
            (103, 100, 1198),
            (102, 98, 1699),
            (103, 98, 2197),
        ],
        [
            (2305, 2299, 199),
            (2295, 2296, 698),
            (2301, 2298, 1198),
            (2299, 2299, 1697),
            (2299, 2298, 2195),
        ],
    ),
    (
        [(55, 55, 203), (57, 62, 702), (56, 55, 1199), (56, 56, 1699), (55, 56, 2199)],
        [
            (2258, 2255, 203),
            (2258, 2256, 701),
            (2258, 2256, 1200),
            (2260, 2258, 1702),
            (2259, 2257, 2200),
        ],
    ),
]


def boxes(sheet, gray):
    """Locate cut lines near the fitted strip, avoiding unrelated print and halftone."""

    def refine(data, estimate):
        # Look for a persistent brightness change over the length of the cut.
        gradient = np.abs(data[4:].astype(np.float32) - data[:-4])
        score = gradient.mean(axis=1)
        return estimate + int(np.argmax(score)) - 8 if score.max() > 16 else estimate

    for block, strips in enumerate(STRIPS[sheet - 1]):
        for band, (left, right, top) in enumerate(strips):
            xs = []
            for i in range(11):
                x = round(left + i * (200 + (right - left) / 10))
                xs.append(refine(gray[top + 16 : top + 384, x - 10 : x + 11].T, x))
            for i, (x0, x1) in enumerate(itertools.pairwise(xs)):
                ys = []
                for j in range(3):
                    y = top + 200 * j
                    ys.append(refine(gray[y - 10 : y + 11, x0 + 8 : x1 - 8], y))
                for j, (y0, y1) in enumerate(itertools.pairwise(ys)):
                    col = block * 10 + i + 1
                    yield (
                        band * 2 + j + 1,
                        21 - col if sheet == 10 else col,
                        [x0 + 5, y0 + 5, x1 - 5, y1 - 5],
                    )


def scan(doc, page):
    p = doc[page - 1]
    [(xref, _, width, height, *_rest)] = p.get_images()
    if (width, height) != (4400, 6800 if page < 186 else 3400) or p.rotation:
        raise ValueError(f"Unexpected scan geometry on PDF page {page}")
    return Image.open(io.BytesIO(doc.extract_image(xref)["image"])).convert("RGB")


def build(pdf, root):
    assets = root / "assets/counters"
    data = root / "data/counters"
    assets.mkdir(parents=True, exist_ok=True)
    data.mkdir(parents=True, exist_ok=True)
    counters = {}
    with pdf.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    with pymupdf.open(pdf) as doc:
        for sheet in range(1, 11):
            section = min(9, sheet)
            page = 181 + (sheet + 1) // 2 if sheet <= 8 else sheet + 177
            if sheet % 2 or sheet == 10:
                image = scan(doc, page)
                gray = cv2.GaussianBlur(np.asarray(image.convert("L")), (5, 5), 1.2)
            name = f"s{section:02}" + ("-back" if sheet == 10 else "")
            atlas = Image.new("RGB", (20 * TILE, 10 * TILE))
            groups = []
            for row, col, box in boxes(sheet, gray):
                key = f"s{section:02}-r{row:02}-c{col:02}"
                x, y = (col - 1) * TILE, (row - 1) * TILE
                tile = image.crop(box).resize((TILE, TILE), Image.Resampling.LANCZOS)
                atlas.paste(tile, (x, y))
                face = {
                    "page": page,
                    "atlas": f"assets/counters/{name}.webp",
                    "x": x,
                    "y": y,
                    "bounds_px": box,
                }
                tags = metadata(section, row, col)
                groups.append((x, y, key, trace(tile, tags["faction"])))
                if sheet == 10:
                    face["label"] = reverse_label(row, col, counters[key]["label"])
                    counters[key]["back"] = face
                else:
                    counters[key] = dict(
                        id=key,
                        section=section,
                        row=row,
                        column=col,
                        front=face,
                        back=None,
                        **tags,
                    )
            (assets / f"{name}.svg").write_text(svg_sheet(groups))
            atlas.save(assets / f"{name}.webp", quality=94, method=5)
            print(name, flush=True)
    index = {
        "schema": 1,
        "confidence": {
            "geometry": "calibrated",
            "pairing": "verified",
            "side": "sheet legend",
            "faction": "sheet group or color",
            "kind": "inferred",
            "label": "manual reading",
        },
        "semantic_confidence": {
            "side": "high",
            "faction": "medium",
            "kind": "medium",
            "label": "medium",
        },
        "source": pdf.name,
        "source_sha256": digest,
        "tile": TILE,
        "columns": 20,
        "rows": 10,
        "counters": [counters[k] for k in sorted(counters)],
    }
    (data / "index.json").write_text(json.dumps(index, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pdf", type=Path)
    parser.add_argument("--root", type=Path, default=Path("."))
    args = parser.parse_args()
    build(args.pdf, args.root)
