"""Partition the original rule scans for blind S02 capture, without OCR."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import re

import numpy as np
from PIL import Image
import pymupdf

from campaign.split import DIGEST, check_source

SOURCE = Path('source/CampaignNorthAfrica.pdf')
LEDGER = Path('data/scan-inventory/pages.jsonl')
PAGES = range(1, 91)
SIZE = (2552, 3300)
PAD = 96


def scan(page):
    """Use every native sample, including the two columns beyond the PDF trim."""
    image, = page.get_images()
    pix = pymupdf.Pixmap(page.parent, image[0])
    if (pix.width, pix.height, pix.n, page.rotation) not in (
            (*SIZE, 1, 0), (*SIZE, 1, 180)):
        raise ValueError('Unexpected scan geometry')
    pixels = Image.frombytes('L', SIZE, pix.samples)
    return pixels.transpose(Image.Transpose.ROTATE_180) if page.rotation else pixels


def gutter(ink, expected):
    """Prefer the least ink across a 17-pixel strip, then the nearest center."""
    counts = np.convolve(ink, np.ones(17, dtype=int), mode='same')
    return min(range(expected - 110, expected + 111),
               key=lambda x: (counts[x], abs(x - expected)))


def bands(number, ink):
    """Candidate layout from the scan. Each tuple ends a band at y."""
    # Seek a quiet row near the top edge. Some legends begin inside the margin.
    header = {1: 1120, 48: 1515}.get(number)
    if header is None:
        rows = ink[:150].sum(axis=1)
        header = min(range(50, 141), key=lambda y: (rows[y-4:y+5].sum(), abs(y-100)))
    yield 'header', header, ()
    if number == 70:
        yield 'table', 2120, ()
        yield 'notes', 3200, ()
    elif number == 71:
        yield 'upper', 1310, (1310,)
        yield 'lower', 3200, (1070,)
    elif number == 72:
        yield 'upper', 1960, ()
        yield 'lower', 3200, ()
    elif number in (47, 73):
        yield 'panel', 3200, ()
    elif number in (1, 2, 3, 48, 49):
        yield 'c', 3200, (1276,)
    else:
        yield 'c', 3200, (920, 1690)
    yield 'footer', SIZE[1], ()


def digest(pixels):
    return sha256(pixels.tobytes()).hexdigest()


def inventory(page, pixels):
    number = page.number + 1
    key = f'p{number:03}'
    regions = []
    top = 0
    ink = np.asarray(pixels) == 0
    for name, bottom, expected in bands(number, ink):
        cuts = []
        if expected:
            counts = ink[top:bottom].sum(axis=0)
            cuts = [gutter(counts, x) for x in expected]
        for i, (left, right) in enumerate(zip([0, *cuts], [*cuts, pixels.width]), 1):
            box = [left, top, right, bottom]
            label = name + (str(i) if cuts else '')
            region = dict(id=f'{key}-{label}', box=box, status='unchecked',
                          sha256=digest(pixels.crop(box)))
            # Count neighboring black pairs once per internal edge.
            if right < pixels.width:
                region['across_right'] = int(ink[top:bottom, right-1:right+1].all(axis=1).sum())
            if bottom < pixels.height:
                region['across_bottom'] = int(ink[bottom-1:bottom+1, left:right].all(axis=0).sum())
            regions.append(region)
        top = bottom
    return dict(schema=1, source_sha256=DIGEST, id=key, page=number, rotation=page.rotation,
                size=list(pixels.size), sha256=digest(pixels), regions=regions)


def build(source=SOURCE):
    check_source(source)
    with pymupdf.open(source) as doc:
        return [inventory(page, scan(page)) for page in doc.pages(0, len(PAGES))]


def encode(records):
    return ''.join(json.dumps(row, separators=(',', ':')) + '\n' for row in records).encode()


def check(records, path=LEDGER):
    if path.read_bytes() != encode(records):
        raise ValueError(f'{path} differs from the scan inventory')


def export(target, directory, box=None, source=SOURCE, ledger=LEDGER):
    match = re.fullmatch(r'p(\d{3})(?:-[a-z0-9]+)?', target)
    if not match or int(match[1]) not in PAGES:
        raise ValueError('Expected a page or region ID from the scan inventory')
    number = int(match[1])
    check_source(source)
    with pymupdf.open(source) as doc:
        page = doc[number - 1]
        pixels = scan(page)
        record = inventory(page, pixels)
    lines = ledger.read_bytes().splitlines(keepends=True)
    if len(lines) != len(PAGES) or lines[number - 1] != encode([record]):
        raise ValueError(f'Scan inventory mismatch for {record["id"]}')
    width, height = pixels.size
    if target == record['id']:
        region = None
        if box is None:
            box = [0, 0, width, height]
        left, top, right, bottom = box
        if not (0 <= left < right <= width and 0 <= top < bottom <= height):
            raise ValueError('Invalid page box')
    else:
        if box is not None:
            raise ValueError('Use --box with a page ID only')
        region = next((r for r in record['regions'] if r['id'] == target), None)
        if region is None:
            raise ValueError(f'Unknown scan region {target}')
        left, top, right, bottom = region['box']
        box = [max(0, left - PAD), max(0, top - PAD),
               min(width, right + PAD), min(height, bottom + PAD)]

    crop = pixels.crop(box)
    directory.mkdir(parents=True, exist_ok=False)
    path = directory / 'scan.png'
    crop.save(path)
    manifest = dict(schema=1, source_sha256=DIGEST, target=target, page=number,
                    page_sha256=record['sha256'], rotation=record['rotation'],
                    box=box, sha256=digest(crop), png_sha256=sha256(path.read_bytes()).hexdigest())
    if region is not None:
        manifest.update(core_box=region['box'], core_sha256=region['sha256'])
    (directory / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument('--write', action='store_true', help='rebuild the ledger')
    action.add_argument('--check', action='store_true', help='compare all pages with the ledger')
    action.add_argument('--page', type=int, metavar='N', choices=PAGES, help='show one scan record')
    action.add_argument('--export', nargs=2, metavar=('ID', 'DIRECTORY'),
                        help='write a blind PNG and coordinator manifest to a new directory')
    parser.add_argument('--box', type=int, nargs=4, metavar=('LEFT', 'TOP', 'RIGHT', 'BOTTOM'),
                        help='exact native pixel bounds for page export')
    args = parser.parse_args()
    if args.box and not args.export:
        parser.error('--box requires --export')
    try:
        if args.export:
            export(args.export[0], Path(args.export[1]), args.box)
        elif args.page:
            check_source(SOURCE)
            with pymupdf.open(SOURCE) as doc:
                page = doc[args.page - 1]
                print(json.dumps(inventory(page, scan(page)), indent=2))
        else:
            records = build()
            if args.write:
                LEDGER.parent.mkdir(parents=True, exist_ok=True)
                LEDGER.write_bytes(encode(records))
            else:
                check(records)
            print(f'{len(records)} pages, {sum(len(r["regions"]) for r in records)} unchecked regions')
    except (OSError, ValueError) as exc:
        parser.error(str(exc))


if __name__ == '__main__':
    main()
