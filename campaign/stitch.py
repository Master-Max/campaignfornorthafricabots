"""Register adjacent scan overlaps and reuse untouched native-resolution tiles."""
import json
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

from .stitch_crop import region

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / "assets/mosaic"
# Aids in the ungridded upper margins extend farther than the printed hexes.
# Pixel cutoffs are measured in the eastern panel's translated frame.
HEADER_CUT = {'AB': 64, 'BC': 117, 'CD': 50, 'DE': 97}
FOCUS = {'AB': 'B1901', 'BC': 'C4901', 'CD': 'D2101', 'DE': 'E0301'}


def registration(tiles, pair):
    points = []
    for tile in tiles:
        scans = tile["scans"]
        if ''.join(s["panel"] for s in scans) == pair:
            a, b = scans
            points.append([a["x"], a["y"], b["x"], b["y"]])
    xy = np.array(sorted(points, key=lambda p: p[1]))
    shifts = xy[:, :2] - xy[:, 2:]
    base = np.rint(np.median(shifts, axis=0)).astype(int)
    # Withhold one center at a time, including the clamped endpoints.
    residuals = []
    for i, point in enumerate(xy):
        mask = np.arange(len(xy)) != i
        predicted = [np.interp(point[1], xy[mask, 1], s[mask]) for s in shifts.T]
        residuals.append(np.linalg.norm(predicted-shifts[i]))
    return dict(id=pair, offset=base.tolist(), controls=xy.tolist(),
                loo_rms_px=round(float(np.mean(np.square(residuals))**.5), 3),
                loo_max_px=round(float(max(residuals)), 3))


def warp_rows(join, y):
    """Eastern source displacement and join position at each western row."""
    lx, ly, rx, ry = np.array(join["controls"]).T
    dx, dy = join["offset"]
    cx = np.interp(y, ly, lx)-dx
    shift_x = np.interp(y, ly, lx-rx)-dx
    shift_y = np.interp(y, ly, ly-ry)-dy
    # Keep the whole eastern address. Cross the oblique sides to the
    # boundary between xx33 and xx01 on alternate rows.
    dist = np.min(np.abs(y[:, None]-ly), axis=1)
    cut = cx - 82 * np.clip((108-dist)/54, 0, 1)
    cut[y<ly[0]-108] = HEADER_CUT[join["id"]]
    if join["id"] == "CD":
        # Keep the eastern edge of C4233 and the west side of D4201.
        cut[(y >= 3250) & (y < ly[0]-108)] = 109
    if join["id"] == "BC":
        # B5134 is unique. C begins with C5001 below it, not C5101.
        mask = (y >= 1938) & (y < ly[0]-108)
        cut[mask] = np.interp(y[mask], [1938, 2119, 2175], [220, 220, 108])
    return shift_x, shift_y, cut


def strip(index, panel, x, width):
    h = panel["height"]
    entries = [v for v in index if v['file'].startswith('assets/tiles/'+panel['panel']+'-')]
    return np.asarray(region(dict(tiles=entries), (x, 0, x+width, h)))


def seam(join, west, east, originals, origin, records):
    dx, dy = join["offset"]
    w, h = 1024, max(west['height'], dy+east['height'])
    y0 = min(0, dy)
    left = strip(originals, west, dx, 350)
    right = strip(originals, east, 0, w+32)
    for start in range(y0, h, w):
        y = np.arange(start, min(start+w, h))
        sx, sy, cut = warp_rows(join, y)
        x = np.arange(w)[None, :]
        # Fade displacement to zero inside the first column of eastern
        # tiles. Ink comes from exactly one scan at every position.
        weight = np.clip((w-1-x)/650, 0, 1)
        u = (x - sx[:, None]*weight).astype('float32')
        v = (y[:, None] - dy - sy[:, None]*weight).astype('float32')
        output = cv2.remap(right, u, v, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
        western = left[y.clip(0, len(left)-1)]
        np.copyto(output[:, :350], western, where=(x[:, :350] < cut[:, None])[:, :, None])
        filename = f'assets/mosaic/{join["id"]}-{(start-y0)//w}.webp'
        Image.fromarray(output).save(ROOT/filename, quality=95, method=4)
        records.append(dict(file=filename, rect=[origin[0]+dx, origin[1]+start, w, len(y)]))


def coordinates(tile, origins, joins):
    s = tile["scans"][-1]
    ox, oy = origins[s["panel"]]
    x, y = s["x"], s["y"]
    if len(tile["scans"]) == 2:
        s = tile["scans"][0]
        ox, oy = origins[s["panel"]]
        return [ox+s["x"], oy+s["y"]]
    if s["panel"] != 'A' and x < 1024:
        join = joins[ord(s['panel'])-66]
        # Solve the inverse sampling transform with fixed-point iteration.
        u, v = float(x), float(y)
        for _ in range(4):
            sx, sy, _ = warp_rows(join, np.array([v+join["offset"][1]]))
            weight = np.clip((1023-u)/650, 0, 1)
            u, v = x+sx[0]*weight, y+sy[0]*weight
        x, y = round(u), round(v)
    return [ox+x, oy+y]


def build():
    DEST.mkdir(parents=True, exist_ok=True)
    sheets = json.loads((ROOT/"assets/tiles/index.json").read_text())
    panels = sheets["panels"]
    tiles = json.loads((ROOT/"data/map/atlas.json").read_text())["hexes"]
    joins = [registration(tiles, pair) for pair in FOCUS]
    origins = {'A': [0, 0]}
    for j in joins:
        a, b = j['id']
        origins[b] = [n+m for n, m in zip(origins[a], j["offset"])]
    originals, records = [], []
    for i, panel in enumerate(panels):
        name = panel["panel"]
        ox, oy = origins[name]
        limit = joins[i]["offset"][0] if i < 4 else panel["width"]
        for x in range(0, panel["width"], 1024):
            for y in range(0, panel["height"], 1024):
                w, h = min(1024, panel["width"]-x), min(1024, panel["height"]-y)
                filename = f"assets/tiles/{name}-{x//1024}-{y//1024}.webp"
                originals.append(dict(file=filename, rect=[x, y, w, h]))
                if (i == 0 or x >= 1024) and x < limit:
                    records.append(dict(file=filename, rect=[ox+x, oy+y, min(w, limit-x), h]))
    for j, a, b in zip(joins, panels, panels[1:]):
        seam(j, a, b, originals, origins[a["panel"]], records)
    width = max(t["rect"][0]+t["rect"][2] for t in records)
    height = max(t["rect"][1]+t["rect"][3] for t in records)
    centers = {t["id"]: coordinates(t, origins, joins) for t in tiles}
    aliases = {t["scans"][0]["id"]: t["id"] for t in tiles if len(t["scans"]) == 2}
    index = dict(schema=1, width=width, height=height, origins=origins, joins=joins,
                 tiles=records, centers=centers, aliases=aliases)
    for j in joins:
        key = FOCUS[j['id']]
        t = next(t for t in tiles if t["id"] == key)
        a, b = t["scans"]
        x, y = centers[key]
        box = [x-550, y-350, x+550, y+350]
        def source_box(s, start, end):
            return [s["x"]-start, s["y"]-350, s["x"]+end, s["y"]+350]
        # Some native scans end less than 195 pixels east of the tie point.
        west = source_box(a, 455, 195)
        west[2] = min(west[2], panels[ord(a["panel"])-65]["width"])
        j['preview'] = dict(focus=key, box=box, west=west, east=source_box(b, 100, 500))
        region(index, box).save(DEST/f'{j["id"]}.webp', quality=96)
        print(j["id"], len(j["controls"]), j["loo_rms_px"], j["loo_max_px"], flush=True)
    svg = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}">']
    overview = Image.new("RGB", (round(width/6), round(height/6)), "#eff0ee")
    for item in records:
        x, y, w, h = item["rect"]
        with Image.open(ROOT/item["file"]) as image:
            href = '../'+item["file"].removeprefix("assets/")
            svg.append(f'<svg x="{x}" y="{y}" width="{w}" height="{h}" overflow="hidden">'
                       f'<image width="{image.width}" height="{image.height}" href="{href}"/></svg>')
            l, t, r, b = [round(v/6) for v in (x, y, x+w, y+h)]
            overview.paste(image.crop((0, 0, w, h)).resize((r-l, b-t), Image.Resampling.LANCZOS), (l, t))
    overview.save(DEST/"overview.webp", quality=91, method=5)
    (DEST/"campaign.svg").write_text("\n".join(svg+["</svg>"])+"\n")
    (ROOT/"data/map/stitch.json").write_text(json.dumps(index, separators=(',', ':'))+"\n")


if __name__ == "__main__":
    build()
