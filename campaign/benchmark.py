"""Measure local scan decoding and cached image copies without running a game."""
import argparse
from io import BytesIO
from pathlib import Path
import platform
from statistics import median
from time import perf_counter_ns

import pymupdf
from PIL import Image, __version__ as pillow

from campaign.stitch_crop import region
import json

SOURCE = Path('source/CampaignNorthAfrica.pdf')
ATLAS = Path('assets/counters/s01.webp')
TILE = Path('assets/tiles/C-1-2.webp')


def decode(path):
    with Image.open(path) as im:
        im.load()
        return im


def sample(fn, samples, batch):
    fn()
    values = []
    for _ in range(samples):
        started = perf_counter_ns()
        for _ in range(batch):
            fn()
        values.append((perf_counter_ns() - started) / batch / 1e6)
    return median(values)


def measure(samples):
    atlas = decode(ATLAS)
    face = atlas.crop((0, 0, 192, 192))
    target = Image.new('RGB', face.size)
    stitch = json.loads(Path('data/map/stitch.json').read_text())
    box = stitch['joins'][1]['preview']['box']
    with pymupdf.open(SOURCE) as doc:
        xref = doc[181].get_images()[0][0]
        def page():
            with Image.open(BytesIO(doc.extract_image(xref)['image'])) as im:
                im.load()
        def place():
            target.paste(face, (0, 0))
        operations = [
            ('PDF p. 182 embedded image', len(doc.extract_image(xref)['image']), page, 1),
            ('Section 1 atlas', ATLAS.stat().st_size, lambda: decode(ATLAS), 1),
            ('Tobruk source tile', TILE.stat().st_size, lambda: decode(TILE), 1),
            ('B/C join, 1100 × 700', None, lambda: region(stitch, box), 1),
            ('Crop one decoded atlas face', None, lambda: atlas.crop((0, 0, 192, 192)), 200),
            ('Copy a cached 192 × 192 face', None, place, 500),
        ]
        print(f'{platform.machine()} · Python {platform.python_version()} · Pillow {pillow} · '
              f'PyMuPDF {pymupdf.VersionBind} · {samples} samples')
        print('| Operation | Encoded bytes | Calls per sample | Median ms per call |')
        print('|---|---:|---:|---:|')
        for label, size, fn, batch in operations:
            value = sample(fn, samples, batch)
            print(f"| {label} | {format(size, ',') if size else '—'} | {batch} | {value:.4f} |")


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--samples', type=int, default=5, choices=range(1, 16))
    measure(parser.parse_args().samples)
