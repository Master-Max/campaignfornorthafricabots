"""Bundle matched PDF crops and original atlas SVG groups for offline inspection."""
from base64 import b64encode
from html import escape
from io import BytesIO
import json
from pathlib import Path
from xml.etree import ElementTree as ET

from PIL import Image
import pymupdf

KEYS = ('s01-r01-c01', 's04-r07-c06', 's03-r07-c06', 's06-r09-c16', 's08-r09-c16', 's09-r06-c01')
NS = '{http://www.w3.org/2000/svg}'
ET.register_namespace('', NS[1:-1])


def image_tag(art, alt):
    if isinstance(art, Image.Image):
        stream = BytesIO()
        art.save(stream, format='WEBP', quality=93)
        mime, data = 'webp', stream.getvalue()
    else:
        mime, data = 'svg+xml', ET.tostring(art, encoding='utf-8')
    return f'<img src="data:image/{mime};base64,{b64encode(data).decode()}" alt="{escape(alt)}">'


def original(doc, page):
    sheet = doc[page-1]
    xref, = [i[0] for i in sheet.get_images()]
    with Image.open(BytesIO(doc.extract_image(xref)['image'])) as src:
        return src.rotate(-sheet.rotation, expand=True)


def counters(doc):
    items = json.loads(Path('data/counters/index.json').read_text())
    records = {row['id']: row for row in items['counters']}
    page = None
    for key in KEYS:
        row = records[key]
        face = row['front']
        if page != face['page']:
            page = face['page']
            sheet = original(doc, page)
        crop = sheet.crop(face['bounds_px'])
        tile = items['tile']
        vec = ET.Element(NS+'svg', viewBox=f'0 0 {tile} {tile}')
        vec.append(ET.parse(Path(face['atlas']).with_suffix('.svg')).find(f".//*[@id='{key}']"))
        label = escape(row['label'])
        yield f'''<figure><div class="pair">{image_tag(crop, 'Scan, '+label)}{image_tag(vec, 'Trace, '+label)}</div>
        <figcaption><b>{label}</b> · {row['faction']}<br><small>{key} · p. {page}</small></figcaption></figure>'''


def maps(doc):
    board = {r['id']: r for r in json.loads(Path('data/map/atlas.json').read_text())['hexes']}
    atlas = ET.parse('assets/map/atlas.svg').getroot()
    groups = {g.get('data-hex-id'): g for g in atlas.findall(NS+'g')}
    for key, heading, caption in [
        ('C4807', 'Tobruk · C4807', 'PDF p. 190 · The coast and adjoining hexes are visible in the schematic. The harbor, lettering, roads and relief remain in the scan.'),
        ('C4501', 'B4534 / C4501 · Sheet join', 'PDF pp. 189–190 · The crops meet at the center of the shared hex. B reads as clear and C as rock or gravel. The schematic uses the eastern reading.'),
    ]:
        target = board[key]
        # Align each scan on the center of the same physical hex.
        crop = Image.new('RGB', (940, 550))
        for pos, point in enumerate(target['scans']):
            x, y = point['x'], point['y']
            sheet = original(doc, 188+ord(point['panel'])-ord('A'))
            left, right = ((0, 940) if len(target['scans']) == 1 else (470*pos, 470*(pos+1)))
            crop.paste(sheet.crop((x-470+left, y-275, x-470+right, y+275)), (left, 0))
            del sheet
        def center(t):
            return 27.71281292*(2*t['q']+t['r']), 48*t['r']
        cx, cy = center(target)
        w, h = 5*55.42562584, 5*55.42562584*550/940
        svg = ET.Element(NS+'svg', viewBox=f'{cx-w/2} {cy-h/2} {w} {h}')
        svg.append(atlas.find(NS+'defs'))
        for k, tile in board.items():
            x, y = center(tile)
            if abs(x-cx) < w/2+32 and abs(y-cy) < h/2+32:
                svg.append(groups[k])
        yield f'''<figure><h3>{heading}</h3><div class="pair">{image_tag(crop, heading+' scan')}{image_tag(svg, heading+' schematic')}</div>
        <figcaption>{caption}</figcaption></figure>'''


STYLE = '''*{box-sizing:border-box}html,body{background:transparent;margin:0;padding:0}
body{font:14px/1.45 var(--font-sans,system-ui,sans-serif);color:var(--foreground,#232521)}
h2,h3,figure,p{margin:0}h2{font-size:16px;font-weight:630}h3{font-size:14px;font-weight:600;margin-bottom:6px}
header,.key{display:flex;align-items:baseline;justify-content:space-between;gap:8px;flex-wrap:wrap}
.key{justify-content:start;gap:14px;font-weight:510;font-size:13px}
.key strong{font:600 12px ui-monospace,monospace;margin-right:4px}
p,figcaption,small{color:var(--muted-foreground,#656760)}p{margin:6px 0 12px;font-size:13px}
.pair,.pieces{display:grid;gap:6px;grid-template-columns:repeat(2,minmax(0,1fr))}
.pieces{grid-template-columns:repeat(3,minmax(0,1fr));gap:16px 20px}
img{display:block;width:100%;max-width:100%;border-radius:3px;outline:1px solid var(--border,#85857a38);outline-offset:-1px}
.pieces img{aspect-ratio:1;object-fit:fill}
figcaption{font-size:13px;margin-top:6px}b{color:var(--foreground,#232521);font-weight:600}
small{font:11px ui-monospace,monospace}section{margin-top:22px;padding-top:14px;border-top:1px solid var(--border,#85857a38)}
section figure{margin-top:14px}section .pair{gap:10px}section img{aspect-ratio:94/55}
@media(max-width:535px){.pieces{grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}.key{font-size:12px}figcaption{font-size:12px}small{font-size:10px}}
@media(prefers-color-scheme:dark){body{color:var(--foreground,#eaeae8)}b{color:inherit}p,figcaption,small{color:var(--muted-foreground,#bcbeba)}}'''


def build():
    with pymupdf.open('source/CampaignNorthAfrica.pdf') as doc:
        pieces = ''.join(counters(doc))
        areas = ''.join(maps(doc))
    Path('review.html').write_text(f'''<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>Campaign for North Africa · Asset comparison</title>
<style>{STYLE}</style><body>
<header><h2>Counter faces</h2><div class="key"><span><strong>A</strong> Scan · left</span><span><strong>B</strong> Vector trace · right</span></div></header>
<p>Compare the small type, unit symbols and color bands. Each pair uses the same footprint.</p>
<div class="pieces">{pieces}</div>
<section><header><h2>Map details</h2><div class="key"><span><strong>A</strong> Scan · left</span><span><strong>B</strong> Terrain SVG · right</span></div></header>
<p>Both views center on the named hex and span roughly five hexes. Blank areas have no modeled cells.</p>
{areas}</section></body></html>''', encoding='utf-8')


if __name__ == '__main__':
    build()
