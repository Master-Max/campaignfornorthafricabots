"""Cache OCR by original page and column. Use Tesseract 5 with English data."""
import argparse
from concurrent.futures import ProcessPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import subprocess

import pymupdf
from PIL import Image

from campaign.split import check_source, DIGEST


def columns(im, count):
    # Find blank gutters in the central band around each expected boundary.
    w, h = im.size
    signal = im.crop((0, h//25, w, h*24//25)).resize((w, 1), Image.Resampling.BOX)
    cuts = [0]
    for i in range(1, count):
        mid = w * i // count
        if count == 3:
            mid += (1 if i == 1 else -1) * w//90
        def score(x):
            return sum(signal.getpixel((j, 0)) for j in range(x-15, x+16)) - abs(x-mid)*.05
        cuts.append(max(range(mid-w//32, mid+w//32), key=score))
    return zip(cuts, cuts[1:] + [w])


def extract(job):
    pdf, n, dest = job
    path = dest / f'{n:03}.txt'
    with pymupdf.open(pdf) as doc:
        dpi = 150 if n >= 180 else 300
        pix = doc[n-1].get_pixmap(dpi=dpi, colorspace=pymupdf.csGRAY)
        im = Image.frombytes('L', (pix.width, pix.height), pix.samples)
    count = 3 if 4 <= n <= 46 or 50 <= n <= 69 or 74 <= n <= 90 else 2 if n in (2,3,49) else 1
    parts = []
    for x, end in columns(im, count):
        crop = im.crop((x, 0, end, im.height))
        raw = b'P5\n%d %d\n255\n' % crop.size + crop.tobytes()
        args = ['tesseract', 'stdin', 'stdout', '--dpi', str(dpi), '--psm',
                '6' if count > 1 else '3', '-c', 'preserve_interword_spaces=1']
        text = subprocess.run(args, input=raw, stdout=subprocess.PIPE, check=True,
                              env=dict(os.environ, OMP_THREAD_LIMIT='1')).stdout.decode()
        parts.append(text.strip())
    temp = path.with_suffix('.tmp')
    temp.write_text('\n\f\n'.join(parts)+'\n')
    temp.replace(path)
    return n


def page_hash(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_cache(folder):
    path = folder / 'index.json'
    if not path.exists():
        return {}
    meta = json.loads(path.read_text())
    if meta.get('source_sha256') != DIGEST or meta.get('schema') != 1:
        raise ValueError(f'Incompatible OCR cache in {folder}. Choose a separate output directory.')
    return meta['pages']


def save_cache(folder, pages):
    data = dict(schema=1, source_sha256=DIGEST, pages=pages)
    temp = folder / 'index.tmp'
    temp.write_text(json.dumps(data, sort_keys=True, indent=2)+'\n')
    temp.replace(folder / 'index.json')


def cached(folder, pages, page):
    path = folder / f'{page:03}.txt'
    return path.is_file() and path.stat().st_size > 0 and pages.get(path.name) == page_hash(path)


def run(pdf, output, pages, jobs):
    check_source(pdf)
    output.mkdir(exist_ok=True, parents=True)
    previous = read_cache(output)
    pending = [p for p in dict.fromkeys(pages) if not cached(output, previous, p)]
    if not pending:
        return
    with ProcessPoolExecutor(jobs) as pool:
        for page in pool.map(extract, [(pdf, n, output) for n in pending]):
            name = f'{page:03}.txt'
            previous[name] = page_hash(output / name)
            save_cache(output, previous)
            print(page, flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('pdf', type=Path)
    parser.add_argument('--jobs', type=int, default=8)
    parser.add_argument('--output', type=Path, default=Path('build/ocr'))
    parser.add_argument('pages', type=int, nargs='*')
    args = parser.parse_intermixed_args()
    pages = args.pages or list(range(1, 182))
    if not all(1 <= p <= 181 for p in pages):
        parser.error('OCR covers pages 1–181')
    run(args.pdf, args.output, pages, args.jobs)
