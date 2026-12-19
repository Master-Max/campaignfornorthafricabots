"""Read a native-resolution area of the registered scan from intersecting tiles."""
import argparse
import json
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]


def region(index, box, root=ROOT):
    left, top, right, bottom = box
    out = Image.new("RGB", (right-left, bottom-top), "#eff0ee")
    for item in index["tiles"]:
        x, y, w, h = item["rect"]
        l, t = max(x, left), max(y, top)
        r, b = min(x+w, right), min(y+h, bottom)
        if l >= r or t >= b:
            continue
        with Image.open(root / item["file"]) as tile:
            out.paste(tile.crop((l-x, t-y, r-x, b-y)), (l-left, t-top))
    return out


def crop(key, radius=1, root=ROOT):
    if not 0 <= radius <= 12:
        raise ValueError("radius must be 0–12 hexes")
    index = json.loads((root/"data/map/stitch.json").read_text())
    key = key.upper()
    key = index["aliases"].get(key, key)
    if key not in index["centers"]:
        raise ValueError(f"No registered hex {key}")
    x, y = index["centers"][key]
    w, h = 110 + radius*189, 120 + radius*163
    return region(index, (x-w, y-h, x+w, y+h), root)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("hex_id")
    parser.add_argument("output", type=Path)
    parser.add_argument("--radius", type=int, default=1)
    args = parser.parse_args()
    crop(args.hex_id, args.radius).save(args.output)
