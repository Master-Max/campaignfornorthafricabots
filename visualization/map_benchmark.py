"""Blind two-cell map packets and provisional exact-kind comparisons."""
import argparse
import hashlib
import json
from pathlib import Path

from campaign import stitch_crop
from .map_review import FILLS, POINTS, ROUTES, SIDES, ROOT

BASE = ROOT / 'data/map-benchmark'
VOCAB = {'fill': list(FILLS), 'point': list(POINTS), 'route': list(ROUTES),
         'water': ['wadi', 'major_river', 'minor_river'],
         'relief': ['slope', 'ridge', 'escarpment'], 'border': ['border']}
# Geographic frames fixed before reader assignment, inclusive row and column.
FRAMES = [
    ('A', 'coastal settlement', 18, 18, 15, 16),
    ('E', 'Nile transport corridor', 10, 12, 29, 29),
    ('C', 'mixed interior', 26, 32, 9, 15),
    ('B', 'A/B overlap', 9, 15, 1, 1),
    ('D', 'sparse interior', 10, 20, 21, 27),
]


def dump(path, obj):
    path.write_text(json.dumps(obj, indent=2) + '\n')


def geometry():
    return {h['id']: h['neighbors'] for h in json.loads((ROOT/'data/map/atlas.json').read_text())['hexes']}


def sample():
    grid = geometry()
    result = {}
    for n, (sheet, zone, top, bottom, left, right) in enumerate(FRAMES, 1):
        pool = []
        for row in range(top, bottom+1):
            for col in range(left, right+1):
                a = f'{sheet}{row:02}{col:02}'
                if sheet == 'B' and row % 2 == 0:
                    continue
                if len(grid[a]) == len(grid[grid[a]['E']]) == 6:
                    pool.append(a)
        key = min(pool, key=lambda a: hashlib.sha256(('map-v1/'+a).encode()).digest())
        result[f'p{n:02}'] = dict(arm='geographic', zone=zone, cells=[key, grid[key]['E']], frame_size=len(pool))
    for packet, zone, key in [('p06','relief and transport','C3527'), ('p07','wadis','B4810')]:
        result[packet] = dict(arm='challenge', zone=zone, cells=[key, grid[key]['E']], frame_size=None)
    index = read(ROOT/'data/map/stitch.json')
    for item in result.values():
        cells = item['cells']
        item['sides'] = sorted({'/'.join(sorted([a,b])) for a in cells for b in grid[a].values()})
        ids = {k for pair in item['sides'] for k in pair.split('/')}
        item['aliases'] = {k:v for k,v in index['aliases'].items() if v in ids}
        item['pages'] = sorted({188 + ord(k[0])-ord('A') for k in ids | item['aliases'].keys()})
        x, y = index['centers'][cells[0]]
        item['box'] = [x-380, y-360, x+568, y+360]
        item['pdf_sha256'] = read(ROOT/'data/chunks.json')['sha256']
        item['registration_sha256'] = digest(ROOT/'data/map/stitch.json')
        image = stitch_crop.region(index, item['box'])
        item['rgb_sha256'] = hashlib.sha256(image.tobytes()).hexdigest()
    return result


def template(packet):
    item = read(BASE/'manifest.json')[packet]
    cells, sides = item['cells'], item['sides']
    return dict(packet=packet, reader='', notes='', vocabulary=VOCAB,
                cells={k: dict(fill=None, point=None) for k in cells},
                sides={k: dict(route=None, water=None, relief=None, border=None) for k in sides})


def export(packet, folder):
    import pymupdf
    from PIL import Image, ImageDraw, ImageFont
    data = template(packet)
    folder.mkdir(exist_ok=True, parents=True)
    index = json.loads((ROOT/'data/map/stitch.json').read_text())
    centers = index['centers']
    item = read(BASE/'manifest.json')[packet]
    if digest(ROOT/'data/map/stitch.json') != item['registration_sha256'] or (
            digest(ROOT/'source/CampaignNorthAfrica.pdf') != item['pdf_sha256']):
        raise ValueError('Registration or source PDF changed')
    left, top, _, _ = item['box']
    image = stitch_crop.region(index, item['box'])
    if hashlib.sha256(image.tobytes()).hexdigest() != item['rgb_sha256']:
        raise ValueError('Registered source crop changed')
    image.save(folder/'source.png')
    ids = {k for pair in data['sides'] for k in pair.split('/')}
    tagged = image.copy()
    draw = ImageDraw.Draw(tagged)
    font = ImageFont.load_default(size=17)
    for k in sorted(ids):
        x, y = centers[k]
        u, v = x-left, y-top
        draw.rounded_rectangle((u-33,v-60,u+33,v-36), 5, fill='#163646')
        draw.text((u,v-48), k, font=font, anchor='mm', fill='white')
        if k in data['cells']:
            draw.ellipse((u-7,v-7,u+7,v+7), outline='red',width=3)
    tagged.save(folder/'labeled.png')
    with pymupdf.open(ROOT/'source/CampaignNorthAfrica.pdf') as pdf:
        pix = pdf[187].get_pixmap(matrix=pymupdf.Matrix(2,2), clip=pymupdf.Rect(556,80,1040,446))
        Image.frombytes('RGB',(pix.width,pix.height),pix.samples).transpose(Image.Transpose.ROTATE_270).save(folder/'key.png')
    dump(folder/'template.json', data)


def read(path):
    def unique(items):
        obj = dict(items)
        if len(obj) != len(items):
            raise ValueError(f'Duplicate key in {path}')
        return obj
    return json.loads(path.read_text(), object_pairs_hook=unique)


def schema():
    def record(properties):
        return dict(type='object', properties=properties, required=list(properties),
                    additionalProperties=False)

    def locations(size, pattern, layers):
        fields = {layer: {'oneOf': [dict(enum=['unknown', 'absent']),
                                    dict(type='array', minItems=1, uniqueItems=True,
                                         items=dict(enum=VOCAB[layer]))]} for layer in layers}
        return dict(type='object', minProperties=size, maxProperties=size,
                    propertyNames=dict(pattern=pattern), additionalProperties=record(fields))

    cell = '[A-E][0-9]{4}'
    obj = record(dict(packet=dict(enum=list(read(BASE/'manifest.json'))), reader=dict(type='string', pattern=r'\S'),
                      notes=dict(type='string'), vocabulary=dict(const=VOCAB),
                      cells=locations(2, f'^{cell}$', ('fill','point')),
                      sides=locations(11, f'^{cell}/{cell}$', ('route','water','relief','border'))))
    obj['$schema'] = 'https://json-schema.org/draft/2020-12/schema'
    return obj


def validate(data):
    import jsonschema
    jsonschema.validate(data, read(BASE/'schema.json'))
    expected = template(data['packet'])
    for group in ('cells', 'sides'):
        if data[group].keys() != expected[group].keys():
            raise ValueError(f"Wrong {group} for {data['packet']}")


def predictions(path):
    from .map_review import Index
    from collections import defaultdict
    result = defaultdict(set)
    if path is None:
        index = Index()
        if index.missing:
            raise ValueError(f'Missing prediction files {index.missing}')
        for key, cell in index.cells.items():
            if cell['terrain'] in FILLS:
                result[key].add(cell['terrain'])
        for a,b,kind in index.marks:
            result[f'{a}/{b}' if b else a].add(kind)
    else:
        grid = geometry()
        aliases = read(ROOT/'data/map/stitch.json')['aliases']
        for line in path.read_text().splitlines():
            row = json.loads(line)
            a,b = [aliases.get(row[k], row[k]) for k in ('hex','to')]
            kind = row['kind']
            if a not in grid or (b is not None and b not in grid[a].values()):
                raise ValueError(f'Invalid endpoints {a}, {b}')
            if kind not in ((*ROUTES,*SIDES,'transport_unknown') if b else (*POINTS,*FILLS)):
                raise ValueError(f'Invalid prediction kind {kind}')
            result['/'.join(sorted([a,b])) if b else a].add(kind)
    return result


def compare(left, right, marks):
    """Score only complete matching layer inventories. Empty predictions abstain."""
    scores = {kind: dict(tp=0, fp=0, fn=0) for kinds in VOCAB.values() for kind in kinds}
    details = []
    for group in ('cells','sides'):
        for key, layers in left[group].items():
            for layer, first in layers.items():
                second = right[group][key][layer]
                predicted = set(marks.get(key, ())).intersection(VOCAB[layer])
                row = dict(location=key, layer=layer, left=first, right=second,
                           predicted=sorted(predicted))
                details.append(row)
                if layer == 'route' and 'transport_unknown' in marks.get(key, ()):
                    row['untyped_transport'] = True
                if 'unknown' in (first,second):
                    row['status'] = 'unknown'
                    continue
                a = set() if first == 'absent' else set(first)
                b = set() if second == 'absent' else set(second)
                if a != b:
                    row['status'] = 'disagreement'
                    continue
                row.update(status='agreement', missed=sorted(a-predicted),
                           extra=sorted(predicted-a), abstained=not predicted)
                for kind in a | predicted:
                    metric = 'fn' if kind not in predicted else 'fp' if kind not in a else 'tp'
                    scores[kind][metric] += 1
    for counts in scores.values():
        tp = counts['tp']
        for metric, error in [('precision','fp'), ('recall','fn')]:
            denominator = tp + counts[error]
            counts[metric] = tp/denominator if denominator else None
    counts = {s: sum(row['status'] == s for row in details)
              for s in ('agreement','disagreement','unknown')}
    counts['abstained'] = sum(row.get('abstained', False) for row in details)
    return dict(packet=left['packet'], arm=read(BASE/'manifest.json')[left['packet']]['arm'], readers=[left['reader'],right['reader']],
                counts=counts, by_kind=scores, comparisons=details,
                status='Provisional reader agreement only. No independent acceptance.')


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def score(first, second, path=None):
    left, right = read(first), read(second)
    validate(left)
    validate(right)
    if left['packet'] != right['packet'] or left['reader'].strip().casefold() == right['reader'].strip().casefold():
        raise ValueError('Need distinct readers of the same packet')
    marks = predictions(path)
    report = compare(left, right, marks)
    report['reading_sha256'] = [digest(first), digest(second)]
    report['manifest_sha256'] = digest(BASE/'manifest.json')
    report['method'] = str(path) if path else 'map_review.Index + semantic terrain'
    normalized = {k: sorted(v) for k,v in sorted(marks.items())}
    report['predictions_sha256'] = hashlib.sha256(json.dumps(normalized).encode()).hexdigest()
    return report


def main(argv=None):
    import jsonschema
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    packet = commands.add_parser('export')
    packet.add_argument('packet', choices=read(BASE/'manifest.json'))
    packet.add_argument('folder', type=Path)
    check = commands.add_parser('validate')
    check.add_argument('reading', type=Path)
    evaluate = commands.add_parser('score')
    evaluate.add_argument('first', type=Path)
    evaluate.add_argument('second', type=Path)
    evaluate.add_argument('--predictions', type=Path)
    args = parser.parse_args(argv)
    try:
        if args.command == 'export':
            export(args.packet, args.folder)
        elif args.command == 'validate':
            validate(read(args.reading))
        else:
            print(json.dumps(score(args.first, args.second, args.predictions), indent=2))
    except (jsonschema.ValidationError, ValueError, OSError, KeyError, TypeError) as exc:
        parser.error(str(exc))


if __name__ == '__main__':
    main()
