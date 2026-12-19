"""Compare provisional map observations with pinned CNA Living Rules facts."""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
from urllib.request import urlopen

from campaign import lookup

DIRECTORY = lookup.ROOT / 'data/comparison/living-map'
MANIFEST = json.loads((DIRECTORY / 'manifest.json').read_bytes())
SNAPSHOT = DIRECTORY / 'facts.jsonl'
ERRATUM = 'D2228/D2328'
POINTS = {'major_city', 'oasis', 'village_bir'}
SIDES = {'road', 'track', 'railroad', 'unfinished_road', 'unfinished_railroad',
         'slope', 'ridge', 'escarpment', 'wadi', 'major_river', 'minor_river', 'border'}


def checked(raw, digest, name):
    if hashlib.sha256(raw).hexdigest() != digest:
        raise ValueError(f'SHA-256 mismatch for {name}')
    return raw


def project(source=None):
    """Use a local upstream tree or fetch only the pinned map JSON files."""
    base = 'https://raw.githubusercontent.com/basmith7/cna/' + MANIFEST['revision']
    lines = []
    for path, digest in MANIFEST['sha256'].items():
        if not path.startswith('data/map/'):
            continue
        if source is None:
            with urlopen(f'{base}/{path}', timeout=30) as response:
                raw = response.read(2_000_000)
        else:
            raw = (source / path).read_bytes()
        data = json.loads(checked(raw, digest, path))
        table = Path(path).stem
        if table == 'seams':
            rows = [p for seam in data[table] for p in seam['pairs']]
        elif table == 'regions':
            rows = [data['split_sheet']['first_east_col']]
        elif table == 'sheets':
            rows = [{key: {k: r[k] for k in ('rows', 'cols', 'odd_rows_shift')}
                     for key, r in data[table].items()}]
        elif table == 'places':
            rows = [{k: x[k] for k in ('id', 'hex', 'hexes', 'kind', 'port') if k in x}
                    for x in data[table]]
        else:
            rows = data[table]
        for row in rows:
            lines.append(json.dumps([table, row], separators=(',', ':'), sort_keys=True))
    return ('\n'.join(lines) + '\n').encode()


def load():
    raw = checked(SNAPSHOT.read_bytes(), MANIFEST['facts_sha256'], SNAPSHOT)
    tables = defaultdict(list)
    for line in raw.splitlines():
        key, row = json.loads(line)
        tables[key].append(row)
    return tables


def pair(a, b):
    return '/'.join(sorted((a, b)))


def geometry(cells, tables):
    """Derive upstream neighbors from row parity, sheet bounds and seam pairs."""
    grid = {key: {} for key in cells}
    sheets, = tables['sheets']
    for key in cells:
        sheet = sheets[key[0]]
        r, c = int(key[1:3]), int(key[3:])
        if not (sheet['rows'][0] <= r <= sheet['rows'][1] and
                sheet['cols'][0] <= c <= sheet['cols'][1]):
            raise ValueError(f'Outside sheet bounds: {key}')
        left = c - int((r % 2 == 1) == (sheet['odd_rows_shift'] == 'west'))
        for direction, row, col in [('E', r, c+1), ('W', r, c-1),
                                    ('NW', r+1, left), ('NE', r+1, left+1),
                                    ('SW', r-1, left), ('SE', r-1, left+1)]:
            other = f'{key[0]}{row:02}{col:02}'
            if other in cells:
                grid[key][direction] = other
    for seam in tables['seams']:
        for side, opposite in [('west', 'east'), ('east', 'west')]:
            neighbors = grid[seam[side]]
            direction = seam[side + '_side']
            if direction in neighbors:
                raise ValueError(f'Overlapping seam: {seam}')
            neighbors[direction] = seam[opposite]
    return grid


def external_sides(tables, grid, cells):
    sides = defaultdict(dict)
    ends = {}
    for row in tables['hexsides']:
        a, b = row['a'], row['b']
        if b is None:
            ends[a, row['side']] = set(row['features'])
            continue
        if b not in grid[a].values():
            raise ValueError(f'Nonadjacent pair: {row["key"]}')
        for mark in row['features']:
            sides[pair(a, b)][mark.replace('-', '_')] = row
    for seam in tables['seams']:
        a, b = seam['west'], seam['east']
        west = ends.pop((a, seam['west_side']), set())
        east = ends.pop((b, seam['east_side']), set())
        if west | east != set(seam['features']) or west ^ east != set(seam.get('one_side_only', [])):
            raise ValueError(f'Inconsistent seam: {seam}')
        for mark in seam['features']:
            sides[pair(a, b)][mark.replace('-', '_')] = seam

    # Country membership implies a boundary only where two land cells meet.
    thresholds, = tables['regions']
    def east(key):
        return int(key[3:]) >= thresholds[str(int(key[1:3]))]

    for a in grid:
        if a.startswith('C') and cells[a]['terrain'] != 'sea':
            for b in grid[a].values():
                if b.startswith('C') and a < b and cells[b]['terrain'] != 'sea' and east(a) != east(b):
                    sides[pair(a, b)]['border'] = {'derived': 'regions'}
    return sides, ends


def compare():
    tables = load()
    cells = list(lookup.records('hexes.jsonl'))
    local = {r['id']: r for r in cells if not r['synthetic_id']}
    other = {r['id']: r for r in tables['hexes'] if r['sheet'] != 'M'}
    aliases = lookup.hex_aliases()
    grid = geometry(other, tables)
    external, ends = external_sides(tables, grid, other)
    shared = local.keys() & other.keys()
    summary = dict(local=len(local), living=len(other), shared=len(shared), aliases=len(aliases),
                   shared_aliases=sum(key in shared for key in aliases.values()),
                   local_only=sorted(local.keys() - shared), living_only=sorted(other.keys() - shared),
                   seams=len(tables['seams']), one_sided=sum(bool(s.get('one_side_only')) for s in tables['seams']),
                   unpaired_ends=len(ends))
    rows = []

    def record(layer, key, status, **details):
        rows.append(dict(layer=layer, key=key, status=status, **details))

    places = {h: p for p in tables['places'] for h in p.get('hexes', [p['hex']])}
    # These are named correspondences only. The synthetic grids are incompatible.
    malta = {p['id']: p for p in tables['places'] if p['hex'].startswith('M')}
    summary['malta_local'] = len(cells) - len(local)
    summary['malta_living'] = len(tables['hexes']) - len(other)
    for cell in cells:
        if cell['synthetic_id'] and cell['name']:
            name = cell['name'].lower().replace(' ', '-').replace('valetta', 'valletta')
            record('malta', cell['id'], 'name_only', local=cell['name'], living=malta.get(name))
    readings = defaultdict(lambda: defaultdict(list))
    excluded = Counter()
    for row in lookup.feature_rows(aliases, lookup.feature_files()):
        a, b = row['hex'], row['to']
        kind = row['kind']
        if a not in shared or (b and b not in shared):
            excluded['outside_shared'] += 1
            continue
        key = pair(a, b) if b else a
        if kind not in (SIDES if b else POINTS):
            excluded[kind] += 1
            record('context', key, 'unsupported', local=row)
            continue
        readings[key][kind].append(row)
    summary['excluded_local_features'] = dict(excluded)
    for (key, direction), marks in ends.items():
        record('context', key, 'unpaired', direction=direction, living=sorted(marks))
    shared_directed = 0
    for key in sorted(local.keys() | other.keys()):
        if key not in shared:
            record('coverage', key, 'unpaired', local=local.get(key), living=other.get(key))
            continue
        cell, ext = local[key], other[key]
        neighbors = {d: h for d, h in cell['neighbors'].items() if h in shared}
        upstream = {d: h for d, h in grid[key].items() if h in shared}
        shared_directed += len(neighbors)
        if neighbors != upstream:
            record('geometry', key, 'different', local=neighbors, living=upstream)
        fill = ext['terrain'].replace('-', '_')
        fill = 'rock_gravel' if fill == 'gravel' else fill
        status = 'same' if cell['terrain'] == fill else 'different'
        if cell['terrain'] == 'coast' or fill == 'major_city':
            status = 'incompatible'
        record('fill', key, status, local=cell['terrain'], method=cell['terrain_method'],
               aliases=cell['aliases'], scans=cell['terrain_disagreement'], pages=cell['pages'],
               living=ext['terrain'], coastal=ext['coastal'])
        if cell['terrain_disagreement']:
            record('scan', key, 'disputed', local=cell['terrain_disagreement'], living=ext)
        if ext['settlement']:
            kind = ext['settlement'].replace('-', '_')
            external[key]['village_bir' if kind in ('village', 'bir') else kind] = ext
        if cell['name'] or key in places:
            place = places.get(key)
            flags = sorted(set(cell['features']) & {'major_city', 'port'})
            remote = sorted(k for k, v in [('major_city', place and place['kind'] == 'major-city'),
                                           ('port', place and place['port'])] if v)
            if cell['name'] and place:
                status = 'same' if flags == remote else 'different'
            else:
                status = 'local_only' if cell['name'] else 'living_only'
            record('place', key, status, local=cell['name'], flags=flags, living=place)
    summary['geometry_differences'] = sum(r['layer'] == 'geometry' for r in rows)
    summary['local_shared_directed'] = shared_directed
    summary['living_shared_directed'] = sum(h in shared for k in shared for h in grid[k].values())
    for key in sorted(readings.keys() | external.keys()):
        for kind in sorted(readings[key].keys() | external[key].keys()):
            here, there = readings[key].get(kind), external[key].get(kind)
            status = 'same' if here and there else ('local_only' if here else 'living_only')
            if here and there and kind in ('slope', 'escarpment'):
                faces = here[0].get('ink_faces', [])
                up = there.get('up')
                relation = 'unknown'
                if len(faces) == 1 and up in key.split('/'):
                    relation = 'conflict' if up in faces else 'same'
                record('orientation', key, relation, ink_faces=faces, up=up,
                       mark=kind, path=here[0]['path'])
            if kind not in SIDES | POINTS:
                status = 'unsupported'
            if key == ERRATUM and kind == 'escarpment':
                record('correction', key, 'erratum', mark=kind, up=None,
                       source='https://www.spigames.net/db_pages/ERR_CampaignforNorthAfrica.pdf#page=1')
            record('side' if '/' in key else 'symbol', key, status, kind=kind,
                   local=here, living=there)
    counts = defaultdict(Counter)
    for row in rows:
        counts[row.get('kind', row['layer'])][row['status']] += 1
    summary['counts'] = dict(counts)
    return summary, rows


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['summary', 'differences', 'lookup', 'rebuild'])
    parser.add_argument('address', nargs='?')
    parser.add_argument('--source', type=Path, help='upstream tree for offline rebuild')
    parser.add_argument('--layer', choices=['coverage', 'geometry', 'fill', 'place', 'symbol',
                                            'side', 'context', 'scan', 'orientation', 'malta', 'correction'])
    parser.add_argument('--status')
    parser.add_argument('--kind')
    parser.add_argument('--limit', type=int, default=5)
    parser.add_argument('--offset', type=int, default=0)
    args = parser.parse_args(argv)
    if (args.action == 'lookup') != bool(args.address):
        parser.error('lookup requires a hex or hex/hex pair')
    if not 1 <= args.limit <= 20 or args.offset < 0:
        parser.error('limit must be 1–20 and offset nonnegative')
    if args.action == 'rebuild':
        raw = checked(project(args.source), MANIFEST['facts_sha256'], SNAPSHOT)
        SNAPSHOT.write_bytes(raw)
        return
    summary, rows = compare()
    if args.action == 'summary':
        print(json.dumps(summary, indent=2, sort_keys=True))
        return
    if args.action == 'lookup':
        aliases = lookup.hex_aliases()
        ids = [aliases.get(h, h) for h in args.address.upper().split('/')]
        if len(ids) > 2 or not all(ids) or len(set(ids)) != len(ids):
            parser.error('expected a hex or hex/hex pair')
        rows = [r for r in rows if set(ids) <= set(r['key'].split('/'))]
    else:
        rows = [r for r in rows if r['status'] != 'same']
    if args.layer:
        rows = [r for r in rows if r['layer'] == args.layer]
    if args.status:
        rows = [r for r in rows if r['status'] == args.status]
    if args.kind:
        rows = [r for r in rows if r.get('kind', r.get('mark')) == args.kind]
    print(json.dumps(dict(total=len(rows), offset=args.offset,
                          results=rows[args.offset:args.offset + args.limit]), indent=2))


if __name__ == '__main__':
    main()
