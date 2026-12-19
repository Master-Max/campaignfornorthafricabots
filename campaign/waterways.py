"""Screen shared atlas sides for watercourse candidates on native scan tiles."""
import json
from itertools import groupby

import numpy as np

from campaign.relief import ROOT, tile


def profiles():
    """Sample across both halves of each shared side in a common scan."""
    cells = {h['id']: h for h in json.loads((ROOT/'data/map/atlas.json').read_text())['hexes']}
    edges = []
    for a, cell in cells.items():
        for b in cell.get('neighbors', {}).values():
            if b <= a:
                continue
            for s in cell['scans']:
                for t in cells[b]['scans']:
                    if s['panel'] == t['panel']:
                        edges.append((s['panel'], s['y'], a, b, s, t))
    along, across = np.mgrid[-44:45:2, -80:81:2]
    for panel, group in groupby(sorted(edges), key=lambda e: e[0]):
        rows = list(group)
        for start in range(0, len(rows), 200):
            batch = rows[start:start+200]
            x1, y1, x2, y2 = np.array([(s['x'],s['y'],t['x'],t['y'])
                                         for *_, s,t in batch]).T[:, :, None, None]
            length = np.hypot(x2-x1, y2-y1)
            nx, ny = (x2-x1)/length, (y2-y1)/length
            x = np.rint((x1+x2)/2 - ny*along + nx*across).astype(int)
            y = np.rint((y1+y2)/2 + nx*along + ny*across).astype(int)
            rgb = np.empty(x.shape+(3,), dtype=np.uint8)
            keys = (y//1024)*16+x//1024
            for k in np.unique(keys):
                use = keys == k
                rgb[use] = tile(panel, k%16, k//16)[y[use]%1024, x[use]%1024]
            for edge, sample in zip(batch,rgb):
                yield edge, sample


# Visual checks of the source. Locra's green stipple, the Charing Cross
# label, sea at Rosetta, lagoon and Alexandria port all survive color tests.
EXCLUDE = {
    'B5602/B5603', 'B5501/B5502', 'B5501/B5601', 'B5502/B5601',
    'B5502/B5602', 'B5503/B5602', 'B5401/B5501', 'D3612/D3713',
    'E4019/E4120', 'E3922/E4021', 'E3514/E3613',
}
READINGS = {
    'E4018/E4019': ('major_river', 'Outlined channel separated from sea by a thin strip of land.'),
    'E3323/E3423': ('major_river', 'Faint dark blue banks continue along this diagonal.'),
    'E1828/E1929': ('major_river', 'Outlined bend offset north of the shared side.'),
    'E3921/E3922': ('minor_river', 'Light channel below lagoon, dark ink near lagoon rim.'),
    'E2723/E2823': ('minor_river', 'Light branch crossed by blue rail ticks.'),
    'E2923/E3023': ('minor_river', 'Light branch beside outlined fork and rail.'),
    'E2327/E2427': ('minor_river', 'Light branch adjacent to outlined fork.'),
    'E1930/E1931': ('minor_river', 'Pale branch overprinted by Cairo symbols and rail.'),
}


def support(mask, width):
    """Count supported transects on the weaker half, omitting the midpoint."""
    central = mask[:, 14:-14].sum(axis=1)
    near = mask[:, 22:-22].any(axis=1)
    margin = mask[:, :8].sum(axis=1) + mask[:, -8:].sum(axis=1)
    good = (central >= width) & near & (margin <= 4)
    return min(good[:22].sum(), good[23:].sum())


def classify(panel, rgb):
    r, g, b = np.moveaxis(rgb.astype(np.int16), -1, 0)
    light = (b-r >= 28) & (b-g >= 4) & (g-r >= 14) & (r >= 103) & (b >= 166)
    n = support(light, 5)
    if n >= 8:
        dark = (b-r >= 86) & (r < 104) & (b-g >= 15)
        blue = (b-r >= 30) & (b-g >= 4) & (g-r >= 14)
        outline = dark[:, 14:-14].sum()
        fill = blue[:, 14:-14].sum()
        major = outline >= 95 or (outline >= 30 and fill >= 875)
        return ('major_river' if major else 'minor_river',
                f'Pale blue ribbon on at least {n}/22 transects per half. '
                f'{outline} dark cyan samples among {fill} blue samples in central strip.')
    # On E, rail ink over delta and color fringes of rivers resemble green
    # bands. No reliable green discriminator there in this pass.
    if panel != 'E':
        green = ((g-r >= 8) & (g-r <= 40) & (g-b >= 22) &
                 (r > 98) & (g > 125) & (b >= 60))
        good = (green[:, 14:-14].sum(axis=1) >= 4) & green[:, 18:-18].any(axis=1)
        n = min(good[:22].sum(), good[23:].sum())
        if n >= 7 and green[:, 14:-14].sum() > 160:
            return 'wadi', f'Green ribbon on at least {n}/22 transects per half.'


def build(samples):
    occupied = {(row['hex'], row['to']) for row in map(json.loads,
                (ROOT/'data/features/relief.jsonl').read_text().splitlines())
                if row['kind'] == 'wadi'}
    rows = {}
    for (panel, _, a, b, s, t), sample in samples:
        key = f'{a}/{b}'
        if (a, b) in occupied or key in EXCLUDE:
            continue
        reading = READINGS.get(key) or classify(panel, sample)
        if reading:
            kind, note = reading
            rows[key] = dict(hex=a, to=b, kind=kind, status='candidate',
                             page=188+'ABCDE'.index(panel), scan_id=f"{s['id']}/{t['id']}",
                             note=note + ' Check against p188 terrain key.')
    return [rows[key] for key in sorted(rows)]


def write(rows):
    path = ROOT/'data/features/observations/waterways.jsonl'
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(''.join(json.dumps(row, separators=(',', ':'))+'\n' for row in rows))


if __name__ == '__main__':
    write(build(profiles()))
