"""Extract candidate relief and border marks from sheet-local atlas edges."""
import json
from pathlib import Path

import cv2
import numpy as np

from .relief import tile

ROOT = Path(__file__).resolve().parents[1]


def edges(atlas):
    cells = {h['id']: h for h in atlas['hexes']}
    for a, cell in sorted(cells.items()):
        for b in sorted(cell['neighbors'].values()):
            if b <= a:
                continue
            scans = {s['panel']: s for s in cells[b]['scans']}
            for first in cell['scans']:
                panel = first['panel']
                if panel in scans:
                    yield a, b, panel, first, scans[panel]


def strip(panel, first, second):
    """Rotate the common side upright. Left faces first, right faces second."""
    start, end = [np.array([s['x'], s['y']]) for s in (first, second)]
    mid = (start + end) / 2
    dx, dy = (end - start) / np.linalg.norm(end - start)
    along, across = np.mgrid[-52:53, -54:55].astype(np.float32)
    x = (mid[0] + dx * across - dy * along).round().astype(int)
    y = (mid[1] + dy * across + dx * along).round().astype(int)
    result = np.full((*x.shape, 3), 255, np.uint8)
    for tx in range(x.min()//1024, x.max()//1024+1):
        for ty in range(y.min()//1024, y.max()//1024+1):
            try:
                block = tile(panel, tx, ty)
            except FileNotFoundError:
                continue
            u, v = x - tx*1024, y - ty*1024
            mask = (u >= 0) & (u < block.shape[1]) & (v >= 0) & (v < block.shape[0])
            result[mask] = block[v[mask], u[mask]]
    return result


# Sheet C, traced south to north. Each string joins two four-digit local addresses.
BORDER = set("""
01200121 01210220 02200221 02200321 03200321 03200420 04190420 04190520 05190520
05190619 06180619 06180719 07180719 07190818 08180819 08190919 09190920 09191019
10181019 10181119 11181119 11181218 12171218 12181318 13181319 13181418 14171418
14171518 15171518 15171617 16161617 16161717 17161717 17171816 18161817 18171917
19171918 19182017 20172018 20182118 21182119 21192218 22182219 22192319 23192320
23202419 24192420 24202520 25202521 25202620 26192620 26202720 27202721 27202820
28192820 28192920 29192920 29203019 30193020 30193120 31193120 31193219 32183219
32183319 33183319 33193418 34183419 34183519 35183519 35183618 36173618 36183718
37183719 37193818 38183819 38193919 38193920 38203920 39203921 39214020 40204021
40214121 41214122
""".split())

# Visually identified confounders including broad fill, names, rail and garrisons.
SKIP = set("""
A0623-A0723 A0822-A0823 A0822-A0922 A0921-A0922 A1023-A1123 A1119-A1120 A1120-A1220
A1220-A1320 A1420-A1421 A4829-A4830 B3601-B3701 B5003-B5004 B5416-B5517 B5501-B5601
B5502-B5601 B5503-B5504 B5508-B5509 B5517-B5518 B5518-B5618 B5603-B5703 B5609-B5610
B5611-B5712 B5618-B5619 B5619-B5720 B5721-B5820 B5725-B5825 B5726-B5825 B5813-B5814
B5814-B5915 B5824-B5825 B5918-B5919 B6019-B6020 C0519-C0520 C0632-C0633 C3532-C3632
C3533-C3632 D3419-D3519 D3420-D3421 D3516-D3615 D3713-D3812 D3905-D3906 D3907-D3908
D3908-D3909 E4031-E4032 D3516-D3616 E3212-E3213 E3512-E3513 E3613-E3614 M0706-M0806
M0805-M0806 M0806-M0906
""".split())

# Additional faint or partially overprinted ochre bands for review.
FAINT = set("""
B5604-B5605 B5605-B5705 B5625-B5726 B5629-B5730 B5705-B5706 B5727-B5827 B5808-B5908
B5808-B5909 B5809-B5909 B5810-B5910 B5912-B6011 C4610-C4710 C4611-C4711 C4612-C4712
C4613-C4713 C4614-C4714 D0502-D0602 D1306-D1406 E1333-E1334 E1334-E1433 E1809-E1909
E1909-E2008 E2001-E2101 E2003-E2004
""".split())


def classify(rgb):
    """Return the mark and which half of the strip carries its ink."""
    r, g, b = cv2.blur(rgb, (5, 5)).astype(np.int16).transpose(2, 0, 1)
    ochre = (r < 201) & (r > 118) & (g - b > 68) & (b < 83) & (r - g < 39)
    grey = (r < 135) & (g < 131) & (b < 125) & (g - b < 47) & (abs(r - g) < 18) & (b > 43)
    tone = g + b * .4
    brown, dark = [], []
    for i, side in enumerate((slice(54, None, -1), slice(54, None))):
        if grey[10:-10, side][:, 7:24].mean() > .38:
            dark.append(i)
        if ochre[10:-10, side][:, 7:24].mean() <= .28:
            continue
        half = tone[:, side]
        core = np.median(half[9:-9, 8:23])
        if core >= 186 or np.percentile(half[9:-9, 24:51], 80) - core <= 18:
            continue
        # Look for repeated light/dark changes in the stippled fringe.
        fringe = half[12:-12, 20:51]
        change = fringe[6:] - fringe[:-6]

        def reversals(threshold):
            return np.minimum((change > threshold).sum(0), (change < -threshold).sum(0)).mean()

        if reversals(17) > 3.4 and reversals(27) > 1.1:
            brown.append(i)
    if dark:
        return 'escarpment', dark
    if brown:
        return ('ridge' if len(brown) == 2 else 'slope'), brown
    return None, []


EXAMPLES = {'C4506-C4605': 'ridge', 'C4706-C4707': 'escarpment', 'C4706-C4806': 'slope'}


def observations(atlas, reader=strip):
    for a, b, panel, first, second in edges(atlas):
        key = f'{a}-{b}'
        source = dict(hex=a, to=b, page=188+'ABCDE'.index(panel),
                      scan_id=f"{first['id']}/{second['id']}")
        if panel == 'C' and a[1:]+b[1:] in BORDER:
            yield dict(source, kind='border', status='observed',
                       note='Repeated transverse blue bars centered on grid side, greenish over darker fill.')
        if key in SKIP:
            continue
        kind, faces = classify(reader(panel, first, second))
        if kind:
            ink = 'Charcoal' if kind == 'escarpment' else 'Ochre with stippled margin'
            facing = ' and '.join((a, b)[i] for i in faces)
            status = 'observed' if EXAMPLES.get(key) == kind else 'candidate'
            yield dict(source, kind=kind, status=status, high_side=None,
                       ink_faces=[(a, b)[i] for i in faces],
                       note=f'{ink} band facing {facing}. Check overprint and fill. Elevation unresolved.')
        elif key in FAINT:
            yield dict(source, kind='slope', status='candidate', high_side=None, ink_faces=[],
                       note='Faint ochre band at grid side. Possible fill or obscured ridge. Direction unresolved.')


def main():
    atlas = json.loads((ROOT/'data/map/atlas.json').read_text())
    path = ROOT/'data/features/observations/landforms.jsonl'
    rows = list(observations(atlas))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(''.join(json.dumps(row, sort_keys=True)+'\n' for row in rows))


if __name__ == '__main__':
    main()
