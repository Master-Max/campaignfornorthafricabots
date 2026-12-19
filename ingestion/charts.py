"""Read chart panels in printed order, with explicit orientation and source pages."""
import argparse
from concurrent.futures import ProcessPoolExecutor
import json
import os
from pathlib import Path
import subprocess

from PIL import Image
import pymupdf

from campaign.split import DIGEST

ROOT = Path('data/charts')
SCAN = Path('source/CampaignNorthAfrica.pdf')
CLOCKWISE = {99: -90, 102: 90, 104: 90, 107: 90, 108: 90, 136: 90}
# Panel boundaries in thousandths of the upright page. Split adjacent tables
# before OCR to avoid joining unrelated columns into the same row.
PANELS = {
    96: [(0,125,610,1000), (610,125,1000,670), (610,670,1000,1000)],
    97: [(0,0,514,310), (514,0,1000,310), (0,310,1000,595), (0,595,1000,1000)],
    98: [(0,0,1000,595), (0,595,411,1000), (411,595,679,1000), (679,595,1000,1000)],
    100: [(0,0,677,625), (677,0,1000,625), (0,625,1000,1000)],
    101: [(0,0,543,772), (543,0,1000,772), (0,772,1000,1000)],
    102: [(0,0,440,1000), (440,0,1000,486), (440,486,1000,1000)],
    103: [(0,0,647,1000), (647,0,1000,1000)],
    105: [(0,0,1000,598), (0,598,568,1000), (568,598,1000,1000)],
    106: [(0,0,498,391), (498,0,1000,391), (0,391,635,774), (635,391,1000,774), (0,774,1000,1000)],
    108: [(0,0,500,184), (500,0,1000,184), (0,184,651,735),
          (651,184,1000,1000), (0,735,651,1000)],
    109: [(0,0,511,392), (511,0,1000,392), (0,392,1000,1000)],
    111: [(0,0,500,1000), (500,0,1000,1000)],
    114: [(0,0,339,1000), (339,0,641,1000), (641,0,1000,1000)],
    115: [(0,0,360,1000), (360,0,662,1000), (662,0,1000,1000)],
    136: [(0,0,501,1000), (501,0,1000,1000)],
    141: [(0,0,520,1000), (520,0,1000,1000)],
    142: [(0,0,659,465), (659,0,1000,465), (0,465,430,1000), (430,465,1000,1000)],
    143: [(0,0,349,1000), (349,0,647,1000), (647,0,1000,1000)],
    146: [(0,0,342,1000), (342,0,643,1000), (643,0,1000,1000)],
    176: [(0,0,388,1000), (388,0,1000,1000)],
    177: [(0,0,352,471), (352,0,1000,471), (0,471,291,1000), (291,471,492,1000), (492,471,714,1000), (714,471,1000,1000)],
    178: [(0,0,416,1000), (416,0,1000,1000)],
    179: [(0,0,540,300), (540,0,1000,300), (0,300,1000,1000)],
}


def recognize(page):
    with pymupdf.open(SCAN) as doc:
        pix = doc[page-1].get_pixmap(dpi=300, colorspace=pymupdf.csGRAY)
        im = Image.frombytes('L', (pix.width, pix.height), pix.samples)
    if page in CLOCKWISE:
        im = im.rotate(-CLOCKWISE[page], expand=True)
    # Alternating row backgrounds are halftone dots in a 1-bit scan.
    # Remove isolated flecks before recognition, keeping the original OCR separately.
    import cv2
    import numpy as np
    cv2.setNumThreads(1)
    _, labels, stats, _ = cv2.connectedComponentsWithStats(
        (np.asarray(im) < 128).astype('uint8'), connectivity=4)
    keep = stats[:, cv2.CC_STAT_AREA] >= 7
    # Outer frames and table borders can masquerade as joined text.
    keep &= (stats[:, cv2.CC_STAT_WIDTH] < im.width // 2)
    keep &= (stats[:, cv2.CC_STAT_HEIGHT] < im.height // 2)
    keep[0] = False
    im = Image.fromarray(np.where(keep[labels], 0, 255).astype('uint8'))
    parts = []
    for bounds in PANELS.get(page, [(0,0,1000,1000)]):
        box = tuple(round(a*b/1000) for a,b in zip(bounds, im.size*2))
        crop = im.crop(box)
        raw = b'P5\n%d %d\n255\n' % crop.size + crop.tobytes()
        result = subprocess.run(['tesseract', 'stdin', 'stdout', '--dpi', '300',
                                 '--psm', '6', '-c', 'preserve_interword_spaces=1', 'tsv'],
                                input=raw, check=True, stdout=subprocess.PIPE,
                                env=dict(os.environ, OMP_THREAD_LIMIT='1'))
        lines = {}
        for row in result.stdout.decode().splitlines()[1:]:
            fields = row.split('\t', 11)
            if len(fields) < 12 or fields[0] != '5':
                continue
            key = tuple(fields[1:5])
            value = fields[11].strip()
            if value:
                lines.setdefault(key, []).append((int(fields[6]), value))
        panel = []
        for words in lines.values():
            text = ''
            for x, word in words:
                text += ' ' * max(int(bool(text)), round(x / 14) - len(text)) + word
            panel.append(text.rstrip())
        parts.append('\n'.join(panel))
    path = ROOT / 'text' / f'{page:03}.txt'
    path.write_text('\n\f\n'.join(parts)+'\n')
    return page


# Physical continuations may cross number changes or share a page with
# another series (145). Retain the series links without merging the OCR.
SERIES = [(107, 108), (112, 113), (114, 115), (116, 132), (133, 134),
          (144, 145), (145, 146), (147, 161), (162, 166), (167, 168), (169, 170)]


def related_pages(page):
    return sorted({p for lo, hi in SERIES if lo <= page <= hi
                   for p in (page-1, page+1) if lo <= p <= hi})


def catalog():
    chunks = json.loads(Path('data/chunks.json').read_text())['chunks']
    for row in (ROOT / 'catalog.txt').read_text().splitlines():
        value, titles = row.split(' ', 1)
        page = int(value)
        part = next(c for c in chunks if c['first'] <= page <= c['last'])
        items = []
        for entry in titles.split(' | '):
            number, _, title = entry.partition('] ')
            items.append(dict(number=number[1:] if title else None, title=title or entry))
        path = (Path('data/ocr') if page <= 95 else ROOT / 'text') / f'{page:03}.txt'
        raw = path.read_text()
        yield dict(page=page, category=part['category'], items=items, text=str(path),
                   rotation_clockwise=CLOCKWISE.get(page, 0),
                   panels=len(raw.split('\f')), words=len(raw.split()),
                   related_pages=related_pages(page),
                   source=f'{SCAN}#page={page}', verified_cells=False)


def index():
    rows = list(catalog())
    if [r['page'] for r in rows] != list(range(91,180)):
        raise ValueError('Expected exactly one record for every page from 91 through 179')
    (ROOT / 'index.json').write_text(json.dumps(rows, ensure_ascii=False, indent=2)+'\n')
    sections = []
    for category in dict.fromkeys(r['category'] for r in rows):
        sections.extend(['## ' + category.replace('-', ' ').title(), '',
                         '| PDF | Contents | Search text |', '|---|---|---|'])
        for row in rows:
            if row['category'] != category:
                continue
            labels = [f"{v['number']} · {v['title']}" if v['number'] else v['title']
                      for v in row['items']]
            adjacent = ' '.join(f'[{p}](../{SCAN}#page={p})' for p in row['related_pages'])
            links = f'<br>Related pages {adjacent}' if adjacent else ''
            sections.append(f"| [{row['page']}](../{row['source']}) | {'<br>'.join(labels)}{links} "
                            f"| [TXT](../{row['text']}) |")
        sections.append('')
    intro = Path('docs/charts.md').read_text().split('<!-- catalog -->')[0]
    Path('docs/charts.md').write_text(intro + '<!-- catalog -->\n\n' + '\n'.join(sections))


if __name__ == '__main__':
    import hashlib
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ocr', action='store_true', help='Regenerate the second OCR pass')
    parser.add_argument('--jobs', type=int, default=4)
    args = parser.parse_args()
    with SCAN.open('rb') as pdf:
        if hashlib.file_digest(pdf, 'sha256').hexdigest() != DIGEST:
            raise ValueError('This catalog requires the original scan')
    if args.ocr:
        (ROOT / 'text').mkdir(exist_ok=True, parents=True)
        with ProcessPoolExecutor(max_workers=args.jobs) as pool:
            for page in pool.map(recognize, range(96,180)):
                print(page, flush=True)
    index()
