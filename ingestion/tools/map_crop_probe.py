"""Exploratory color and shape probes for three fixed radius-one source crops only.

Run from the repository root after exporting the packets in ingestion/map-methods.md.
All coordinates are (x, y) from the upper left. No review records are inputs.
"""

from pathlib import Path

import cv2
import numpy as np
import pymupdf

# Hand-picked swatches in the displayed, rotated key at 2x.
KEY = {"sea": (635, 257), "river": (500, 747), "city": (370, 397),
       "rail": (520, 519), "wadi": (501, 632)}
# Descriptions of visible ink at these coordinates, not verified feature labels.
PROBES = {
    "C4807": [("sea", 409, 98), ("rail", 230, 438)],
    "E1829": [("river", 380, 321), ("city", 495, 338), ("rail", 146, 274)],
    "A0106": [("wadi E", 382, 275), ("wadi NE", 346, 215)],
}


def key_colors():
    with pymupdf.open("source/CampaignNorthAfrica.pdf") as doc:
        pix = doc[187].get_pixmap(matrix=pymupdf.Matrix(2, 2),
                                  clip=pymupdf.Rect(556, 80, 1040, 446))
        key = np.rot90(np.frombuffer(pix.samples, np.uint8).reshape(
            pix.height, pix.width, 3), -1)
    return np.array([key[y-1:y+2, x-1:x+2].mean((0, 1)) for x, y in KEY.values()])


def side_fractions(mask, dx=0, dy=0):
    y, x = np.indices(mask.shape)
    x = x - 299 - dx
    y = y - 283 - dy
    fractions = []
    for angle in np.arange(6) * np.pi / 3:
        c, s = np.cos(angle), np.sin(angle)
        # Side midpoint is 94 px from the center. Trim both vertices.
        strip = (abs(c*x + s*y - 94) <= 27) & (abs(-s*x + c*y) <= 38)
        fractions.append(mask[strip].mean())
    return np.array(fractions)


def loop_counts(yellow):
    # Connected non-yellow islands serve as a rough proxy for enclosed loops.
    _, _, stats, centers = cv2.connectedComponentsWithStats((~yellow).astype(np.uint8))
    sizes = stats[:, cv2.CC_STAT_AREA]
    keep = (sizes > 20) & (sizes < 740) & (stats[:, 2] > 4) & (stats[:, 3] > 4)
    return [int((np.linalg.norm(centers[keep] - p, axis=1) < 80).sum())
            for p in [(111, 283), (299, 283), (487, 283), (299, 471)]]


def main():
    palette = key_colors()
    print("Key RGB", dict(zip(KEY, palette.round(1).tolist())))
    for name, samples in PROBES.items():
        path = Path(f"build/check-{name}/source.png")
        raw = cv2.imread(str(path))
        if raw is None or raw.shape != (566, 598, 3):
            raise ValueError(f"Expected 598x566 source crop at {path}")
        rgb = cv2.blur(raw, (3, 3))[:, :, ::-1].astype(np.int16)
        r, g, b = rgb.transpose(2, 0, 1)
        masks = {
            "blue": b - r > 20,
            "light blue": (b - r > 50) & (b > 180),
            "olive": (g - r > 7) & (g - b > 16),
        }
        yellow = (r > 211) & (g > 147) & (r - g > 20) & (g - b > 67)
        print(name, "loops W, center, E, below:", loop_counts(yellow))
        print("Side occupancy % E SE SW W NW NE")
        for label, mask in masks.items():
            print(label, (100 * side_fractions(mask)).round(1))
        shifted = np.array([side_fractions(masks["olive"], dx, dy)
                            for dx in (-5, 0, 5) for dy in (-5, 0, 5)])
        print("Olive extremes with shifts (percentage points of area)")
        print((100 * shifted.min(0)).round(1), (100 * shifted.max(0)).round(1))
        print("Chip, nearest key, distances in key order, mask hits / 25 in mask order")
        for label, x, y in samples:
            box = np.s_[y-2:y+3, x-2:x+3]
            distances = np.linalg.norm(palette - rgb[box].mean((0, 1)), axis=1)
            hits = [int(m[box].sum()) for m in masks.values()]
            print(label, (x, y), list(KEY)[distances.argmin()], distances.round(1), hits)


if __name__ == "__main__":
    main()
