"""Generate unreviewed color leads along atlas hexsides from original scan tiles.

This deliberately emits uncertain leads, not a complete feature inventory.
"""
import argparse
import json
from functools import lru_cache
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]


@lru_cache(maxsize=32)
def tile(panel, x, y):
    with Image.open(ROOT / f'assets/tiles/{panel}-{x}-{y}.webp') as im:
        return np.asarray(im.convert('RGB'))


def sample(panel, x, y):
    tx, ty = int(x)//1024, int(y)//1024
    if tx < 0 or ty < 0:
        return None
    try:
        a = tile(panel, tx, ty)
    except FileNotFoundError:
        return None
    ix, iy = int(x)%1024, int(y)%1024
    if iy >= a.shape[0] or ix >= a.shape[1]:
        return None
    return a[iy, ix]


def classify(pixels):
    """Return distinct colored-ink leads; colors are not feature identities."""
    a = np.asarray(pixels, dtype=np.int16)
    if len(a) < 300:
        return []
    r, g, b = a.T
    green = (g > r * 1.08) & (g > b * 1.07) & (g < 190) & (r < 155)
    blue = (b > r * 1.18) & (g > r * 1.12) & (r < 160) & (b < 230)
    # Require ink across several samples; pale map sea, names and roads can
    # still trigger the tests. No absence conclusion follows from a miss.
    return [name for name, mask in [('green', green), ('blue', blue)] if mask.sum() >= 24]


def build():
    atlas = json.loads((ROOT/'data/map/atlas.json').read_text())
    cells = {h['id']: h for h in atlas['hexes']}
    for a in sorted(cells):
        for b in sorted(set(cells[a].get('neighbors', {}).values())):
            if b <= a or b not in cells:
                continue
            sa = {s['panel']: s for s in cells[a]['scans']}
            sb = {s['panel']: s for s in cells[b]['scans']}
            for panel in sorted(sa.keys() & sb.keys()):
                x1, y1 = sa[panel]['x'], sa[panel]['y']
                x2, y2 = sb[panel]['x'], sb[panel]['y']
                dx, dy = x2-x1, y2-y1
                length = (dx*dx+dy*dy)**.5
                if not 150 < length < 230:
                    continue
                nx, ny = dx/length, dy/length
                # Sample central 70 px of the edge, excluding its vertices.
                pixels = []
                for along in range(-35, 36, 3):
                    for across in range(-12, 13, 2):
                        x = (x1+x2)/2 - ny*along + nx*across
                        y = (y1+y2)/2 + nx*along + ny*across
                        p = sample(panel, x, y)
                        if p is not None:
                            pixels.append(p)
                colors = classify(pixels)
                if colors:
                    yield {'hex': a, 'to': b, 'kind': 'relief_unknown',
                           'status': 'candidate', 'page': 188+'ABCDE'.index(panel),
                           'scan_id': f'{sa[panel]["id"]}/{sb[panel]["id"]}',
                           'note': f'{", ".join(colors)} ink near shared side; inspect original scan; may be other map artwork'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=ROOT/'data/features/relief-leads.jsonl')
    args = parser.parse_args()
    # Preserve multiple sheet observations without duplicating the undirected
    # edge/kind key; the other reading remains available in atlas.json.
    unique = {}
    for row in build():
        key = (row['hex'], row['to'], row['kind'])
        if key in unique:
            unique[key]['note'] += f'; also candidate on p{row["page"]} ({row["scan_id"]})'
        else:
            unique[key] = row
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(''.join(json.dumps(v, sort_keys=True)+'\n' for v in unique.values()))


if __name__ == '__main__':
    main()
