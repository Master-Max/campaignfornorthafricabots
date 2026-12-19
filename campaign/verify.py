"""Verify source identity, file coverage and internal links. No OCR accuracy claim."""
import csv
import json
from pathlib import Path
import re

from PIL import Image
import pymupdf

from campaign.ocr import cached, read_cache
from campaign.split import check_source, DIGEST, STARTS

PDF = Path('source/CampaignNorthAfrica.pdf')


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(Path(path).read_text())


def check_chunks(data, total):
    require(data['sha256'] == DIGEST, 'Chunk source mismatch')
    expected = 1
    for part in data['chunks']:
        start = part['first']
        require(start == expected and part['last'] >= start, f'Page gap or overlap at {expected}')
        require(STARTS.get(start) == part['category'], f'Wrong category at {start}')
        require(part['file'] == f"{start:03}-{part['category']}.pdf", f'Wrong chunk file at {start}')
        expected = part['last'] + 1
    require(expected == total+1 and len(data['chunks']) == len(STARTS), 'Incomplete PDF coverage')


def check_image(path, size):
    with Image.open(path) as image:
        require(image.size == size, f'{path}: expected {size}, got {image.size}')
        image.load()


def check_tiles(doc):
    root = Path('assets/tiles')
    info = read(root / 'index.json')
    step = info['tile']
    require(step == 1024, 'Unexpected map tile size')
    expected = set()
    for n, panel in enumerate(info['panels']):
        key = panel['panel']
        require(key == 'ABCDE'[n] and panel['page'] == 188+n, 'Map panel order')
        page = doc[187+n]
        image, = page.get_images()
        w, h = image[2:4]
        if page.rotation in (90, 270):
            w, h = h, w
        require((w, h) == (panel['width'], panel['height']), f'Unexpected panel geometry on {key}')
        check_image(root / f'{key}.webp', (round(w/5), round(h/5)))
        for x in range(0, w, step):
            for y in range(0, h, step):
                path = root / f'{key}-{x//step}-{y//step}.webp'
                expected.add(path)
                check_image(path, (min(step, w-x), min(step, h-y)))
    require(len(expected) == 385 and set(root.glob('*-*-*.webp')) == expected, 'Map tile count')
    return len(expected)


def check_tables():
    atlas = {r['id']: r for r in read('data/map/atlas.json')['hexes']}
    with Path('data/locations.csv').open() as f:
        locations = list(csv.DictReader(f))
    require(len({v['place'] for v in locations}) == len(locations) == 31, 'Location count')
    for location in locations:
        name = location['place']
        for key in ('major_city', 'port', 'assigned_garrison', 'victory_condition'):
            require(location[key] in ('0', '1'), f'Bad {key} in {name}')
        ids = location['hexes'].split()
        require(bool(ids) == (name != 'Bizerta'), f'Unexpected off-map location: {name}')
        for key in ids:
            require(atlas[key].get('name') == name, f'Location differs at {key}')
            for feature in ['major_city', 'port']:
                require((feature in atlas[key]['features']) == (location[feature] == '1'),
                        f'{feature} differs at {key}')
    with Path('data/terrain.csv').open() as f:
        terrain = list(csv.DictReader(f))
    require(len({v['terrain'] for v in terrain}) == len(terrain) == 27, 'Terrain count')
    for row in terrain:
        require(None not in row and None not in row.values(), f'Incomplete terrain row: {row}')
        require(row['non_motorized_cp'] and row['motorized_cp'], f'Missing CP cost: {row}')
        require(all(1 <= int(n) <= 13 for n in row['notes'].split()), f'Unknown note: {row}')
    return len(atlas)


def check_pages():
    folder = Path('data/ocr')
    manifest = read_cache(folder)
    require(len(manifest) == 181, 'Incomplete OCR manifest')
    for page in range(1, 182):
        require(cached(folder, manifest, page), f'Raw OCR differs on page {page}')
    links = []
    for md in Path('data/rules').glob('*.md'):
        pages = re.findall(r'## \[PDF page (\d+)\]\(../../source/CampaignNorthAfrica.pdf#page=(\d+)\)', md.read_text())
        for label, number in pages:
            require(label == number, f'Wrong PDF link in {md}: {number}')
            links.append(int(number))
    require(sorted(links) == list(range(1, 91)), 'Incomplete rulebook PDF links')
    chart_docs = Path('docs/charts.md').read_text()
    for entry in read('data/charts/index.json'):
        page = entry['page']
        require(entry['source'] == f'{PDF}#page={page}', f'Wrong source for chart page {page}')
        require(f"[{page}](../{entry['source']})" in chart_docs, f'Missing chart link {page}')
        require(Path(entry['text']).read_text().strip(), f'Empty chart page {page}')
        links.append(page)
    forms = read('data/logs/forms.json')['forms']
    require(len(forms) == 13 and {f['page'] for f in forms} == {180, 181}, 'Log sheet inventory')
    for form in forms:
        require(Path(form['asset']).is_file(), f"Missing form {form['id']}")
    links.extend([180, 181])
    counters = read('data/counters/index.json')
    require(counters['source_sha256'] == DIGEST, 'Counter source mismatch')
    require(len(counters['counters']) == 1800, 'Counter inventory')
    links.extend(sorted({c[side]['page'] for c in counters['counters']
                         for side in ('front', 'back') if c[side]}))
    links.extend(p['page'] for p in read('assets/tiles/index.json')['panels'])
    require(sorted(links) == list(range(1, 193)), 'Missing or duplicated source pages across categories')


def verify():
    check_source(PDF)
    with pymupdf.open(PDF) as doc:
        require(len(doc) == 192, 'Expected 192 source pages')
        check_chunks(read('data/chunks.json'), len(doc))
        count = check_tiles(doc)
    check_pages()
    cells = check_tables()
    return f'Structure checked for 192 PDF pages, 181 OCR files, {count} map tiles and {cells} cells.'


if __name__ == '__main__':
    print(verify())
