"""Generate tiled scan facsimiles for the offline map inspector."""
from concurrent.futures import ProcessPoolExecutor
from io import BytesIO
from pathlib import Path
import argparse
import json

import pymupdf
from PIL import Image

TILE = 1024


def panel(job):
    pdf, i, target = job
    key = 'ABCDE'[i]
    with pymupdf.open(pdf) as doc:
        page = doc[187+i]
        xref, = [img[0] for img in page.get_images()]
        with Image.open(BytesIO(doc.extract_image(xref)['image'])) as original:
            image = original.rotate(-page.rotation, expand=True)
    image.resize(tuple(round(v/5) for v in image.size), Image.Resampling.LANCZOS).save(
        target / f'{key}.webp', quality=82)
    for x in range(0, image.width, TILE):
        for y in range(0, image.height, TILE):
            rect = (x, y, min(image.width, x+TILE), min(image.height, y+TILE))
            image.crop(rect).save(target / f'{key}-{x//TILE}-{y//TILE}.webp', quality=85, method=4)
    return dict(panel=key, page=188+i, width=image.width, height=image.height)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('pdf', type=Path)
    args = parser.parse_args()
    dest = Path('assets/tiles')
    dest.mkdir(exist_ok=True, parents=True)
    with ProcessPoolExecutor(3) as pool:
        panels = list(pool.map(panel, [(args.pdf, i, dest) for i in range(5)]))
    (dest / 'index.json').write_text(json.dumps(dict(tile=TILE, panels=panels), indent=2)+'\n')
