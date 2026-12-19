"""Offline comparison of the printed September formation tables and local candidates."""
import argparse
from collections import defaultdict
from hashlib import sha256
import json
from pathlib import Path

BASE = Path('data/external/sep1979-formations')
COUNTERS = Path('data/semantic/counters.jsonl')
PRINT = '293537c9442d5b76d50f03c7b33ffd0f00bd624e6ac84d1307cb26f76d9ff60e'
READERS = {
    'a': '74e25628dd8a8f8188b170def5a4cc9c2f23edfbe9dc26408b12a502b72690c3',
    'b': 'eaac0d226432e69369f5e7c762bc077e111c4637c1ee506ab1ad122f7bc80799',
}
COLUMNS = ('note', 'unit', 'abbreviation', 'id_code', 'toe', 'arrives')
TABLES = {'61': (3, 'upper', 14), '62': (3, 'lower', 14), '63': (4, 'lower', 15)}


def read_capture(base, reader):
    raw = (base / f'{reader}.json').read_bytes()
    if sha256(raw).hexdigest() != READERS[reader]:
        raise ValueError(f'frozen reader {reader} changed')
    capture = json.loads(raw)
    if capture['reader'] != reader or capture['source_sha256'] != PRINT:
        raise ValueError(f'wrong lineage for {reader}')
    return capture['formations']


def candidates(path):
    labels = defaultdict(list)
    with path.open() as stream:
        for piece in map(json.loads, stream):
            if piece['faction'] == 'Italian' and piece['kind'] == 'Ground unit':
                labels[piece['front']['label']].append(piece)
    return labels


def build(base=BASE, counters=COUNTERS):
    a, b = (read_capture(base, reader) for reader in READERS)
    labels = candidates(counters)
    formations = {}
    for key, left, right in zip(TABLES, a, b, strict=True):
        page, region, count = TABLES[key]
        # Both note paraphrases were read against the print. Only wording differs.
        if (dict(left, notes=None) != dict(right, notes=None)
                or left['page'] != page or len(left['rows']) != count
                or left['uncertainties']):
            raise ValueError(f'check table {key}')
        table = {k: left[k] for k in ('page', 'number', 'name', 'type', 'morale')}
        table.update(region=region, rows={})
        formations[key] = table
        for index, cells in enumerate(left['rows'], 1):
            row_id = f'sep1979-{key}-{index:02}'
            row = dict(zip(COLUMNS, cells, strict=True))
            table['rows'][row_id] = row
            matches = labels[row['abbreviation']]
            if not matches or any(p['guide_page'] != 91 or p['front']['page'] != 182
                                  for p in matches):
                raise ValueError(f'check local candidates for {row_id}')
            row['candidate_ids'] = sorted(p['id'] for p in matches)
            row['ambiguous_label'] = len(matches) > 1
            if row['abbreviation'] in ('61', '62'):
                # Guide p91 shows the 102 Trn parent beneath these labels.
                row['other_parent_ids'] = [p['id'] for p in matches
                                           if p['id'] in ('s01-r06-c15', 's01-r06-c16')]
                row['at_press'] = 'p45 section 1 A: 61 and 62 HQ belong to 102'
            if key == '63' and row['id_code'] in ('b', 'h'):
                row['at_press'] = 'p45 section 1 A: missing HQ stripe'
            if row['note'] == 'a':
                row['parent'] = 'Libyan Tank Command'
                row['initial_attachment'] = key
                row['local_oa'] = {'page': 149, 'note': 'b', 'regiment': 'Aresca',
                                   'id_code': 'k', 'toe': '9 x CV33'}
                row['local_deployment'] = {'page': 78, 'case': '60.31',
                                           'hex': {'62': 'C3918', '63': 'C4120'}[key]}
    return {
        'source': {
            'url': 'https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf',
            'sha256': PRINT, 'reader_sha256': READERS,
            'columns': ['Notes', 'Unit', 'Counter Abbreviation', 'ID Code',
                        'TOE & Weapon System(s)', 'Arrives'],
            'comparison': 'Headers and all rows agree. Both notes agree in meaning.',
        },
        'local': {
            'pdf': 'source/CampaignNorthAfrica.pdf',
            'sha256': '836c14949c4fef1b066043e19a570256b22598d8ae2948d26844b949f53b60a5',
            'counters': str(COUNTERS), 'guide_page': 91, 'front_page': 182,
            'basis': 'Italian ground front label matches only. All links are candidates.',
        },
        'formations': formations,
    }


def validate(base=BASE, counters=COUNTERS):
    expected = build(base, counters)
    actual = json.loads((base / 'assessment.json').read_bytes())
    if actual != expected:
        raise ValueError('assessment differs from frozen readings or candidate evidence')
    return actual


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('query', nargs='?', help='formation number, row ID or abbreviation')
    parser.add_argument('--write', action='store_true', help='rebuild assessment from pinned inputs')
    args = parser.parse_args()
    if args.write:
        (BASE / 'assessment.json').write_text(json.dumps(build(), indent=2) + '\n')
    data = validate()
    if args.query is None:
        print('Checked 3 formations, 43 rows and both frozen captures.')
        return 0
    results = {}
    for key, table in data['formations'].items():
        rows = {rid: row for rid, row in table['rows'].items()
                if args.query in (key, rid, row['abbreviation'], table['name'])}
        if rows:
            results[key] = dict(table, rows=rows)
    print(json.dumps(dict(data, formations=results), indent=2))
    return 0 if results else 1


if __name__ == '__main__':
    raise SystemExit(main())
