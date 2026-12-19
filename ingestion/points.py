"""Recover printed point symbols from original north-up panels, preserving review state."""
import csv
from io import BytesIO
import json
from pathlib import Path

import cv2
import numpy as np
from PIL import Image
import pymupdf

from .split import check_source, DIGEST

PDF = Path('source/CampaignNorthAfrica.pdf')
ROOT = Path('data/features')
OUT = ROOT / 'points.jsonl'
THRESHOLDS = {'village_bir': .71, 'airfield': .65, 'oasis': .45, 'port': .38,
              'training_area': .50}


def readings():
    marked = {}
    for line in (ROOT / 'point-readings.txt').read_text().splitlines():
        if not line or line.startswith('#'):
            continue
        if line.startswith('['):
            kind = line[1:-1]
            continue
        scan, _, name = line.lstrip('?').partition(' ')
        key = scan, kind
        if key in marked:
            raise ValueError(f'Duplicate {key}')
        marked[key] = ('disputed' if line.startswith('?') else 'observed', name)
    return marked


def panel(doc, key):
    page = doc[187 + 'ABCDE'.index(key)]
    xref, = [img[0] for img in page.get_images()]
    with Image.open(BytesIO(doc.extract_image(xref)['image'])) as im:
        return im.rotate(-page.rotation, expand=True)


def inks(crop):
    size = crop.width // 2
    rgb = cv2.resize(np.asarray(crop), (size, size), interpolation=cv2.INTER_AREA)
    r, g, _ = cv2.split(rgb.astype('float32'))
    cyan = np.clip((g-r-8)/44, 0, 1) * np.clip((168-r)/47, 0, 1)
    return cyan, np.clip((r-g+28)/35, 0, 1), np.clip((111-g)/41, 0, 1), np.clip((185-r)/80, 0, 1)


def crop(image, scan, radius):
    x, y = scan['x'], scan['y']
    return image.crop((x-radius, y-radius, x+radius, y+radius))


def templates(doc, source):
    # Coordinates in half-size 200 px crops around the original printed symbols.
    samples = [('A2010', 'port', 1, 54, 14, 92, 51),
               ('M0305', 'airfield', 0, 35, 19, 77, 77),
               ('B0513', 'oasis', 0, 16, 9, 99, 79),
               ('C4321', 'training_area', 2, 6, 38, 93, 72)]
    y, x = np.mgrid[-10:11, -10:11]
    result = {'village_bir': ((0, 2, 3), (x*x+y*y <= 47).astype('float32'))}
    for sheet in 'ABC':
        with panel(doc, sheet) as im:
            for key, kind, channel, l, t, r, b in samples:
                s = source[key][1]
                if s['panel'] == sheet:
                    result[kind] = ((channel,), inks(crop(im, s, 100))[channel][t:b, l:r].copy())
    return result


def score(ink, template):
    if ink.std() < .03:
        return 0
    h, w = template.shape
    response = cv2.matchTemplate(ink, template, cv2.TM_CCOEFF_NORMED)
    _, peak, _, (x, y) = cv2.minMaxLoc(response)
    # Reject flat sea/terrain artifacts, plus maxima in a neighboring cell.
    if ink[y:y+h, x:x+w].std() < .1:
        return 0
    dx, dy = abs(x*2+w-len(ink)), abs(y*2+h-len(ink))
    return peak if dx <= 95 and dy + dx/1.732 <= 110 else 0


def detect(doc, source):
    patterns = templates(doc, source)
    for sheet in 'ABCDE':
        with panel(doc, sheet) as image:
            for key, (_, s) in source.items():
                if s['panel'] != sheet:
                    continue
                small, wide = (inks(crop(image, s, n)) for n in (100, 139))
                for kind, (channels, shape) in patterns.items():
                    sizes = (small, wide) if kind in ('port', 'village_bir') else (small,)
                    value = max(score(size[i], shape) for size in sizes for i in channels)
                    if value >= THRESHOLDS[kind]:
                        yield key, kind, round(value, 3)


def records(source, scores):
    marked = readings()
    ports = {r['place']: r['hexes'] for r in csv.DictReader(Path('data/locations.csv').read_text().splitlines())
             if r['port'] == '1'}
    found = {}
    for key, kind in sorted(marked.keys() | scores.keys()):
        physical, scan = source[key]
        status, name = marked.get((key, kind), ('candidate', ''))
        note = 'Template match only. Inspect the symbol in the scan.'
        if status == 'observed':
            note = 'Printed symbol read visually. Label spelling is provisional.'
        elif status == 'disputed':
            note = 'Faint ring above training figures. Confirm the anchor against the original.'
        if kind == 'port' and name in ports and physical not in ports[name].split():
            note += f' Anchor center differs from the p73 settlement address {ports[name]}.'
        if kind == 'training_area':
            note += ' AXIS' if key[0] in 'ABC' else ' CMNWLTH'
        if key.startswith('M') and kind != 'port':
            note += ' Printed numeral ' + {'airfield':'6', 'flying_boat_basin':'3',
                                           'flying_boat_alighting_area':'1'}[kind] + '.'
        item = dict(hex=physical, to=None, kind=kind, status=status,
                    page=188+'ABCDE'.index(scan['panel']), scan_id=key, note=note)
        if name:
            item['name'] = name
        if (key, kind) in scores:
            item['score'] = scores[key, kind]
        # A direct observation takes priority over another sheet's match.
        old = found.get((physical, kind))
        if not old or (old['status'] == 'candidate' and status != 'candidate'):
            found[physical, kind] = item
    return [found[k] for k in sorted(found)]


def build():
    check_source(PDF)
    cells = json.loads(Path('data/map/atlas.json').read_text())['hexes']
    source = {s['id']: (h['id'], s) for h in cells for s in h['scans']}
    with pymupdf.open(PDF) as doc:
        scores = {(key, kind): score for key, kind, score in detect(doc, source)}
    items = records(source, scores)
    OUT.write_text(''.join(json.dumps(r, separators=(',', ':'))+'\n' for r in items))
    report = dict(source_sha256=DIGEST, scans=len(source), hexes=len(cells), thresholds=THRESHOLDS,
                  panels={p: sum(s['panel'] == p for _, s in source.values()) for p in 'ABCDE'},
                  by_kind={k: {status: sum(r['kind']==k and r['status']==status for r in items)
                               for status in ('candidate', 'observed', 'disputed')}
                           for k in sorted({r['kind'] for r in items})})
    (ROOT/'point-coverage.json').write_text(json.dumps(report, indent=2)+'\n')
    print(len(items), 'records from', len(source), 'scans')


if __name__ == '__main__':
    build()
