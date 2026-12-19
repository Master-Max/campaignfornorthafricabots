"""Rebuild the hex atlas from the five original map scans."""
import argparse
import csv
import json
from pathlib import Path

import cv2
import numpy as np
import pymupdf

from campaign.map import HexMap
from campaign.map_render import render_svg

# Inclusive runs of numbered sea and land hexes, transcribed at the coast.
# All rows farther south are full. Even rows stop at xx33.
COAST = {
    "A": {
        **{r: [(1, end), (start, 34)] for r, (end, start) in enumerate([
            (13, 19), (12, 21), (10, 22), (10, 24), (8, 24), (8, 25),
            (6, 25), (6, 26), (5, 26),
        ], 20)},
        **{r: [(start, 34)] for r, start in enumerate([
            27, 27, 28, 27, 28, 27, 27, 26, 26, 25, 26, 25, 25, 25, 25,
            25, 25, 25, 26, 26, 27, 27, 28, 29, 30, 31, 32, 32,
        ], 29)},
    },
    "B": {r: [(start, end)] for r, (start, end) in enumerate([
        (1, 32), (1, 32), (1, 31), (1, 31), (1, 31), (1, 31),
        (2, 30), (4, 28), (5, 25), (11, 23),
    ], 52)},
    "C": {
        41: [(1, 23), (26, 34)], 42: [(1, 22), (28, 33)],
        **{r: [(1, end)] for r, end in enumerate([22, 21, 21, 21, 21, 19, 8, 6], 43)},
        51: [(4, 5)],
    },
    "D": {
        **{r: [(1, end)] for r, end in enumerate([32, 30, 22], 34)},
        37: [(1, 17), (21, 22)],
        **{r: [(1, end)] for r, end in enumerate([16, 16, 11, 4, 1], 38)},
    },
    "E": {
        32: [(1, 1), (5, 33)], 33: [(1, 1), (7, 34)],
        **{r: [(start, 34)] for r, start in enumerate([8, 10, 11, 13, 13, 14, 17, 18], 34)},
        42: [(18, 32)], 43: [(24, 31)], 44: [(26, 29)],
    },
}
ORIGINS = dict(A=(212, 10160), B=(150, 10153), C=(110, 10134),
               D=(110, 10150), E=(155, 10145), M=(212, 1740))
COLORS = {
    'clear': '#f8ebc9', 'salt_marsh': '#e8d281', 'desert': '#eab642',
    'rock_gravel': '#eec983', 'rough': '#c3a575', 'mountain': '#9c773e',
    'heavy_vegetation': '#8aa365', 'delta': '#bcbe76', 'swamp': '#9fb990',
    'sea': '#86bde0', 'coast': '#b0d6d7',
}


def addresses(panel):
    """Yield row, column as read with the map's geographic north up."""
    if panel == 'M':
        for row in range(1, 10):
            for col in range(1, 8 + row % 2):
                yield row, col
        return
    bounds = COAST[panel]
    for row in range(1, max(bounds) + 1):
        for start, end in bounds.get(row, [(1, 34)]):
            for col in range(start, min(end, 33 + row % 2) + 1):
                yield row, col


def locate(image, panel):
    """Fit scan distortion with a locally smoothed grid of template matches."""
    reduced = cv2.resize(image[:, :, 1], None, fx=1/3, fy=1/3, interpolation=cv2.INTER_AREA)
    template = np.full((81, 81), 255, np.uint8)
    outline = np.array([(40, 4), (71, 22), (71, 58), (40, 76), (9, 58), (9, 22)])
    cv2.polylines(template, [outline], True, 0, 2)
    response = cv2.matchTemplate(reduced, template, cv2.TM_CCOEFF_NORMED)
    rows, cols = np.array(list(addresses(panel))).T
    x0, y0 = ORIGINS[panel]
    predicted = np.column_stack((x0 + 188.2 * (cols - 1 + (rows % 2 == 0) / 2),
                                 y0 - 161.9 * (rows - 1)))
    matches = []
    for x, y in predicted:
        u, v = round(x/3)-40, round(y/3)-40
        left, top = max(u-14, 0), max(v-14, 0)
        region = response[top:v+15, left:u+15]
        dy, dx = np.unravel_index(region.argmax(), region.shape)
        matches.append(((left+dx+40)*3+1, (top+dy+40)*3+1, region.max()))
    xy = np.array(matches)
    offsets = xy[:, :2] - predicted
    good = xy[:, 2] > .35
    for _ in range(3):
        field = np.zeros((66, 37, 3))
        field[rows[good], cols[good]] = np.column_stack((offsets[good], np.ones(sum(good))))
        blurred = cv2.GaussianBlur(field, (17, 17), 1.8, borderType=cv2.BORDER_CONSTANT)
        values = blurred[rows, cols]
        local = values[:, :2] / np.maximum(values[:, 2:], 1e-7)
        good = (xy[:, 2] > .22) & (np.linalg.norm(local-offsets, axis=1) < 10)
    centers = predicted + local
    centers[good] += .7 * (xy[good, :2] - centers[good])
    return zip(rows.tolist(), cols.tolist(), np.rint(centers).astype(int).tolist())


# Mixed fills checked directly against the symbols on the scans.
OBSERVED = {
    'heavy_vegetation': 'A5131 A5231 A5232 A5333 B5501 B5601 B5602 B5703',
    'swamp': ('E3921 E3922 E3923 E3924 E3925 E3926 E4019 E4020 E4021 E4022 '
              'E4024 E4025 E4119 E4122 E4123 E4124 E4224 E4225 E4131 E4132 E4230 E3311 E3312 E3412 E3413 E3414'),
    'salt_marsh': ('E2316 E2317 E2318 E2416 B2905 B3003 B3103 B4517 B5530 '
                   'B1403 B1404 B1405 B1502 B1503 B1504 B1505 B1506 '
                   'B1601 B1602 B1603 B1604 B1605 B1702 B1703 B1704 B1705 B1706 '
                   'B1802 B1803 B1804 B1805 B1806 B1903 B1904 B1905 B1906 '
                   'B2003 B2004 B2005 B2006 B2204 B2205 B2206 B2303 B2304 B2305'),
}
OBSERVED = {key: terrain for terrain, keys in OBSERVED.items() for key in keys.split()}


def classify(image, x, y, key):
    """Estimate the main ground fill from the hex interior, suppressing halftones."""
    if key in OBSERVED:
        return OBSERVED[key]
    panel = key[0]
    row = int(key[1:3])
    patch = image[y-80:y+80, x-80:x+80]
    b, g, r = cv2.split(cv2.resize(patch, (40, 40), interpolation=cv2.INTER_AREA).astype(np.int16))
    sea = (b > 183) & (b-r > 42) & (g > 149)
    water = sea.mean()
    if water > .88:
        return 'sea'
    if panel == 'E' and ((g-r > -14) & (g-b > 55) & (g > 161)).mean() > .08:
        return 'delta'
    # The Nile and its tributaries share the sea ink.
    if water > .045 and (panel != 'E' or row >= 31):
        return 'coast'
    marsh = (r > 210) & (r < 242) & (g > 199) & (b > 110) & (b < 161) & (r-g < 19)
    if marsh.mean() > .09:
        return 'salt_marsh'
    mountain = (r < 190) & (g > 105) & (g < 160) & (b < 62) & (r-g > 18)
    if mountain[8:-8, 8:-8].mean() > .16:
        return 'mountain'
    if ((r < 208) & (r > 150) & (r-g > 12) & (g-b > 45) & (b > 60)).mean() > .09:
        return 'rough'
    if ((r > 205) & (g < 205) & (b < 70)).mean() > .10:
        return 'desert'
    if ((r > 238) & (r-g > 16) & (b < 155)).mean() > .105:
        return 'rock_gravel'
    return 'clear'


def build(pdf, locations):
    tiles = {}
    with pymupdf.open(pdf) as document:
        for index, sheet in enumerate('ABCDE'):
            page = document[187 + index]
            xref, = [entry[0] for entry in page.get_images()]
            raw = np.frombuffer(document.extract_image(xref)['image'], np.uint8)
            image = np.rot90(cv2.imdecode(raw, cv2.IMREAD_COLOR), -page.rotation // 90).copy()
            for panel in ('AM' if sheet == 'A' else sheet):
                for row, col, (x, y) in locate(image, panel):
                    key = f'{panel}{row:02d}{col:02d}'
                    # Place Malta in a disconnected part of the same axial plane.
                    q = col - 1 + row // 2 + index * 33
                    r = 1 - row - (52 if panel == 'M' else 0)
                    if panel == 'M':
                        q += 26
                    tile = tiles.setdefault((q, r), dict(q=q, r=r, scans=[], sources=[]))
                    terrain = classify(image, x, y, key)
                    tile.update(id=key, terrain=terrain,
                                terrain_method='visual' if key in OBSERVED else 'inferred')
                    tile['scans'].append(dict(panel=sheet, id=key, x=x, y=y, terrain=terrain))
                    tile['sources'].append(f'p{188 + index}:{key}')
                    if panel == 'M':
                        tile['synthetic_id'] = True
    by_id = {s['id']: t for t in tiles.values() for s in t['scans']}
    for key, name, features in (
        ('M0106', 'Hal Far', ['airfield']), ('M0205', 'Safi', ['airfield']),
        ('M0305', 'Luqa', ['airfield']), ('M0403', 'Takali', ['airfield']),
        ('M0107', 'Kalafrana', ['flying_boat_basin']),
        ('M0406', 'Valetta', ['port', 'flying_boat_alighting_area']),
    ):
        by_id[key].update(name=name, features=features)
    with locations.open(encoding='utf8') as stream:
        for entry in csv.DictReader(stream):
            for key in entry['hexes'].split():
                tile = by_id[key]
                tile['name'] = entry['place']
                tile['sources'].append('p73')
                tile['features'] = [f for f in ('major_city', 'port') if entry[f] == '1']
    atlas = dict(id_method='grid-derived except synthetic Malta IDs',
                 topology_method='axial geometry, p72 and printed seams',
                 playability='unverified', hexes=list(tiles.values()))
    board = HexMap(atlas)
    for tile in tiles.values():
        tile['neighbors'] = board.neighbors(tile['id'])
    return atlas


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('pdf', type=Path, nargs='?', default=Path('source/CampaignNorthAfrica.pdf'))
    args = parser.parse_args()
    atlas = build(args.pdf, Path('data/locations.csv'))
    data = Path('data/map/atlas.json')
    vector = Path('assets/map/atlas.svg')
    for path in (data, vector):
        path.parent.mkdir(parents=True, exist_ok=True)
    with data.open('w', encoding='utf8') as stream:
        metadata = {k: v for k, v in atlas.items() if k != 'hexes'}
        stream.write(json.dumps(metadata)[:-1] + ',"hexes":[\n')
        stream.write(',\n'.join(json.dumps(t, separators=(',', ':')) for t in atlas['hexes']))
        stream.write('\n]}\n')
    vector.write_text(render_svg(HexMap(atlas), terrain_colors=COLORS, labels=False), encoding='utf8')


if __name__ == '__main__':
    main()
