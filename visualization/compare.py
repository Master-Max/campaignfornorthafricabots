"""Bundle matched PDF crops and scan-backed exports for offline inspection."""
from base64 import b64encode
from html import escape
from io import BytesIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from campaign.counters_export import export
from xml.etree import ElementTree as ET

from PIL import Image
import pymupdf

KEYS = ('s01-r01-c01', 's04-r07-c06', 's03-r07-c06', 's06-r09-c16', 's08-r09-c16', 's09-r06-c01')
NS = '{http://www.w3.org/2000/svg}'
ET.register_namespace('', NS[1:-1])


def image_tag(art, alt, *, lossless=False):
    if isinstance(art, Image.Image):
        stream = BytesIO()
        art.save(stream, format='WEBP', quality=93, lossless=lossless)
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
        with TemporaryDirectory() as temp:
            path = Path(temp) / f'{key}.svg'
            export(key, path)
            vec = ET.parse(path).getroot()
        label = escape(row['label'])
        yield f'''<figure><div class="pair">{image_tag(crop, 'Scan, '+label, lossless=True)}{image_tag(vec, 'Atlas export, '+label)}</div>
        <figcaption><b>{label}</b> · {row['faction']}<br><small>{key} · p. {page}</small></figcaption></figure>'''


def joins(doc):
    index = json.loads(Path('data/map/stitch.json').read_text())
    west = original(doc, 188)
    for n, join in enumerate(index['joins']):
        pair, preview = join['id'], join['preview']
        east = original(doc, 189+n)
        focus = preview['focus']
        alias = next(key for key, value in index['aliases'].items() if value == focus)
        with Image.open(f'assets/mosaic/{pair}.webp') as merged:
            images = [west.crop(preview['west']), east.crop(preview['east']), merged]
            labels = [f'{pair[0]} · p. {188+n}', f'{pair[1]} · p. {189+n}', f'{pair[0]} + {pair[1]} · joined']
            parts = []
            for art, label in zip(images, labels):
                art = art.resize((round(art.width*.5), round(art.height*.5)), Image.Resampling.LANCZOS)
                parts.append(f'<div><small>{label}</small>{image_tag(art, label)}</div>')
            yield f'<figure><h3>{alias} / {focus}</h3><div class="join">{"".join(parts)}</div></figure>'
        west = east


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
section figure{margin-top:14px}.join{display:grid;grid-template-columns:65fr 60fr 110fr;gap:8px}
.join small{display:block;margin-bottom:5px}section h3{margin-bottom:3px}
@media(max-width:450px){.join{gap:4px}.join small{font-size:10px}}
@media(max-width:535px){.pieces{grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}.key{font-size:12px}figcaption{font-size:12px}small{font-size:10px}}
@media(prefers-color-scheme:dark){body{color:var(--foreground,#eaeae8)}b{color:inherit}p,figcaption,small{color:var(--muted-foreground,#bcbeba)}}'''


def build():
    with pymupdf.open('source/CampaignNorthAfrica.pdf') as doc:
        pieces = ''.join(counters(doc))
        areas = ''.join(joins(doc))

    Path('visualization/review.html').write_text(f'''<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>Campaign for North Africa · Asset comparison</title>
<style>{STYLE}</style><body>
<header><h2>Counter faces</h2><div class="key"><span><strong>A</strong> PDF crop · left</span><span><strong>B</strong> Atlas export · right</span></div></header>
<p>Each 192 × 192 export preserves the scanned type and symbols. Compare the fine strokes and edges after resampling.</p>
<div class="pieces">{pieces}</div>
<section><h2>Four map joins</h2>
<p>The first two crops show the original sheet edges. The third aligns them at the shared hex, keeping one copy of its printed address. All three previews use the same scale.</p>
{areas}</section></body></html>''', encoding='utf-8')


if __name__ == '__main__':
    build()
