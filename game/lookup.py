"""Read a bounded slice of the local archive. Run from any working directory."""
import argparse
import csv
from collections import Counter, defaultdict
from functools import cache
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
PDF = 'source/CampaignNorthAfrica.pdf'
DOMAINS = ('rule', 'section', 'chart', 'page', 'counter', 'hex', 'feature', 'log')


@cache
def data(path):
    return json.loads((ROOT / 'data' / path).read_text(encoding='utf-8'))


def records(path):
    with (ROOT / 'data/semantic' / path).open(encoding='utf-8') as stream:
        for line in stream:
            yield json.loads(line)


@cache
def statuses():
    if not (ROOT / 'data/evidence/index.json').exists():
        return {}
    return {r['id']: r['status'] for r in data('evidence/index.json')['records']}


def hit(kind, key, title, page, path, certainty, **related):
    return dict(kind=kind, id=key, title=title, page=page, source=f'{PDF}#page={page}',
                path=path, certainty=certainty, **related)


@cache
def lines(category):
    return (ROOT / 'data/rules' / f'{category}.txt').read_text().splitlines()


def excerpt(row):
    words = []
    for line in lines(row['category'])[row['line']:row['line']+12]:
        if re.match(r'^\[\d+\.\d+\]|^PDF page ', line):
            break
        words.extend(line.split())
        if len(words) >= 100:
            break
    text = ' '.join(words)
    return text if len(text) <= 510 else text[:510].rsplit(' ', 1)[0] + '…'


def rule_hits(query, section=False):
    rows = data('rules/index.json')
    query = query.strip('[]')
    if section:
        if not re.fullmatch(r'\d+(?:\.0)?', query):
            raise ValueError('Section takes a major number such as 12 or 12.0')
        prefix = query.split('.')[0] + '.'
        matching = [r for r in rows if r['number'].startswith(prefix)]
        # Show the section heading and its amendments before the body cases.
        def section_order(r):
            if r['number'] == prefix+'0':
                return (0, r['kind'] != 'rule')
            return (1 if r['kind'] == 'addendum' else 2, len(r['number']))
        matching.sort(key=section_order)
    else:
        if query.isdecimal():
            query += '.0'
        matching = [r for r in rows if query in (r['number'], r.get('printed_number'), r['anchor'])]
        if not matching and not re.match(r'^\d', query):
            matching = [r for r in rows if query.casefold() in r['title'].casefold()
                        and (len(r['number'].split('.')[1]) == 1 or r['kind'] != 'rule')]
    for r in matching:
        category = r['category']
        extra = dict(number=r['number'], text=f"data/rules/{category}.txt:{r['line']}",
                     evidence=f"campaign.evidence show {r['anchor']}")
        if r['anchor'] in statuses():
            extra['evidence_status'] = statuses()[r['anchor']]
        if 'printed_number' in r:
            extra['printed_number'] = r['printed_number']
        if r['number'] == '54.14':
            extra['continuation'] = 'data/rules/logistics-continued.txt:5 (PDF p. 74)'
        if not section:
            extra['excerpt'] = excerpt(r)
        yield hit(r['kind'], r['anchor'], r['title'], r['page'],
                  f"data/rules/{category}.md#{r['anchor']}", 'transcription, check scan', **extra)
    if not section:
        yield from chart_hits(query, by_number=True)


def chart_hits(query, by_number=False):
    if not by_number:
        for row in data('rules/index.json'):
            if row['kind'] == 'chart' and (row['number'] == query or query.casefold() in row['title'].casefold()):
                yield hit('chart', row['number'], row['title'], row['page'],
                          'data/rules/reference.md#' + row['anchor'], 'manual transcription, check scan')
    for entry in data('charts/index.json'):
        for item in entry['items']:
            number = item['number']
            if number != query and (by_number or query.casefold() not in item['title'].casefold()):
                continue
            yield hit('chart', number or str(entry['page']), item['title'], entry['page'],
                      entry['text'], 'search OCR, cells unverified',
                      rotation_clockwise=entry['rotation_clockwise'],
                      related_pages=entry.get('related_pages', []))


def page_hits(query):
    if not query.isdecimal() or not 1 <= int(query) <= 192:
        raise ValueError('PDF pages run from 1 to 192')
    page = int(query)
    part = next(c for c in data('chunks.json')['chunks'] if c['first'] <= page <= c['last'])
    category = part['category']
    extra = {}
    if page <= 181:
        extra['raw'] = f'data/ocr/{page:03}.txt'
    if page <= 90:
        path = f'data/rules/{category}.md'
        ids = [r['number'] for r in data('rules/index.json') if r['page'] == page]
        if ids:
            extra['first_heading'], extra['last_heading'] = ids[0], ids[-1]
        if page == 45:
            extra['addenda'] = 'Rule clarifications and counter corrections continue onto p. 46'
        if page == 74:
            extra['continues'] = '54.14 from p. 69'
    elif page <= 179:
        row = next(r for r in data('charts/index.json') if r['page'] == page)
        path = row['text']
        extra['contents'] = [i['title'] for i in row['items']]
        extra['rotation_clockwise'] = row['rotation_clockwise']
        extra['related_pages'] = row.get('related_pages', [])
    elif page <= 181:
        path = 'visualization/logs.md'
        extra['forms'] = [v['id'] for v in data('logs/forms.json')['forms'] if v['page'] == page]
    elif page <= 187:
        path = 'visualization/counters.md'
        extra['sheets'] = [f's{n:02}' for n in range(1, 10) if 182+(n-1)//2 == page]
        if page == 187:
            extra['sheets'] = ['s09-back']
    else:
        path = 'game/map.md'
        extra['panel'] = 'ABCDE'[page-188]
    yield hit('page', str(page), category, page, path, 'source page, derivatives unverified', **extra)


def counter_hits(query):
    key = query.casefold()
    for line, row in enumerate(records('counters.jsonl'), 1):
        for side in ('front', 'back'):
            face = row[side]
            if not face or (key != row['id'] and key not in face['label'].casefold()):
                continue
            yield hit('counter', row['id'], face['label'], face['page'],
                      f'data/semantic/counters.jsonl:{line}', row['review_status'],
                      face=side, faction=row['faction'], affiliation=row['side'],
                      classification=row['kind'], confidence=row['confidence'],
                      guide_page=row['guide_page'], corrections='PDF pp. 45–46')


QUARANTINED = ('observations/luna-nile',)


def feature_files():
    yield from ('points', 'routes', 'relief')
    for path in sorted((ROOT / 'data/features/observations').glob('*.jsonl')):
        layer = 'observations/' + path.stem
        if layer not in QUARANTINED:
            yield layer


def hex_aliases():
    return {a: h['id'] for h in records('hexes.jsonl') for a in h['aliases']}


def feature_rows(aliases, sources):
    for layer in sources:
        path = Path('data/features') / (layer + '.jsonl')
        if not (ROOT / path).exists():
            continue
        with (ROOT / path).open(encoding='utf-8') as stream:
            for line, raw in enumerate(stream, 1):
                row = json.loads(raw)
                for field in ('hex', 'to'):
                    row[field] = aliases.get(row[field], row[field])
                yield dict(row, path=f'{path}:{line}')


def feature_hits(query):
    aliases = hex_aliases()
    ids = [aliases.get(k, k) for k in query.upper().split('/')]
    if len(ids) > 2 or not all(ids):
        raise ValueError('Use one feature kind, status, address or address/address pair')
    for row in feature_rows(aliases, feature_files()):
        ends = [row['hex'], row['to']]
        if len(ids) == 2:
            if set(ids) != set(ends):
                continue
        elif ids[0] not in ends and query.lower() not in (row['kind'], row['status']):
            continue
        key = '/'.join(filter(None, ends))
        fields = {k: v for k, v in row.items() if k not in ('page', 'kind', 'path')}
        yield hit('feature', key, row['kind'], row['page'], row['path'],
                  row['status'] + ', pending review', **fields)


def add_feature_summaries(results):
    cells = {r['id']: r for r in results if r['kind'] == 'hex'}
    if not cells:
        return
    aliases = hex_aliases()
    incident = defaultdict(list)
    excluded = defaultdict(list)
    for sources, groups in ((feature_files(), incident), (QUARANTINED, excluded)):
        for row in feature_rows(aliases, sources):
            for key in (row['hex'], row['to']):
                if key in cells:
                    groups[key].append(row)
    for key, cell in cells.items():
        rows = incident[key]
        rows.sort(key=lambda r: ('disputed', 'observed', 'candidate').index(r['status']))
        cell['feature_records'] = dict(
            total=len(rows), by_status=dict(Counter(r['status'] for r in rows)),
            by_kind=dict(Counter(r['kind'] for r in rows)),
            sample=[{k: r[k] for k in ('kind', 'status', 'hex', 'to', 'path')} for r in rows[:5]],
            lookup=f'feature {key}', scope='Provisional incident records. Missing marks are unknown.')
        if excluded[key]:
            cell['quarantined'] = dict(total=len(excluded[key]),
                                       reason='Misplaced Nile batch, excluded from feature counts',
                                       paths=[r['path'] for r in excluded[key][:3]])


def hex_hits(query):
    key = query.upper()
    for line, row in enumerate(records('hexes.jsonl'), 1):
        if key not in row['aliases'] and key != row['id'] and key not in (row.get('name') or '').upper():
            continue
        panel = key[0] if key in row['aliases'] else row['id'][0]
        page = 188 + 'ABCDE'.index(panel) if panel in 'ABCDE' else row['pages'][0]
        yield hit('hex', row['id'], row.get('name') or row['terrain'], page,
                  f'data/semantic/hexes.jsonl:{line}',
                  'local Malta ID' if row['synthetic_id'] else 'grid address, terrain unverified',
                  terrain=row['terrain'], terrain_method=row['terrain_method'],
                  aliases=row['aliases'], pages=row['pages'], features=row['features'],
                  neighbors=row['neighbors'], review_status=row['review_status'],
                  terrain_disagreement=row['terrain_disagreement'])
    with (ROOT / 'data/locations.csv').open() as f:
        for place in csv.DictReader(f):
            if not place['hexes'] and key in place['place'].upper():
                yield hit('location', place['place'], 'Off map', 73, 'data/locations.csv', 'transcription')


def log_hits(query):
    form, _, field = query.lower().partition(':')
    if not field and '.' in form:
        form, field = '', form
    for item in data('logs/forms.json')['forms']:
        if form not in item['id'] and form not in item['title'].lower():
            continue
        if field:
            for entry in item['fields']:
                if field in entry['id'].lower() or field in entry['label'].lower():
                    yield hit('field', item['id']+':'+entry['id'], entry['label'], item['page'],
                              'data/logs/forms.json', 'reconstructed field geometry',
                              field_type=entry['type'], box=entry['box'], panel=item['panel'])
        else:
            yield hit('log', item['id'], item['title'], item['page'], 'data/logs/forms.json',
                      'reconstructed form', panel=item['panel'], fields=len(item['fields']),
                      example_field=item['fields'][0]['id'], related='rule 4.5')


def lookup(domain, query, *, limit=5, offset=0):
    query = query.strip()
    if not query or len(query) > 120 or not 1 <= limit <= 20 or offset < 0:
        raise ValueError('Use a query of 1–120 characters, limit 1–20 and a nonnegative offset')
    handlers = dict(rule=rule_hits, section=lambda v: rule_hits(v, True), page=page_hits,
                    chart=chart_hits, counter=counter_hits, hex=hex_hits, feature=feature_hits, log=log_hits)
    matches = list(handlers[domain](query))
    results = matches[offset:offset+limit]
    if domain == 'hex':
        add_feature_summaries(results)
    return dict(domain=domain, query=query, total=len(matches), offset=offset, results=results)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('domain', choices=DOMAINS)
    parser.add_argument('query', help='Number, title, ID, label, place or form:field')
    parser.add_argument('--json', action='store_true')
    parser.add_argument('--limit', type=int, default=5)
    parser.add_argument('--offset', type=int, default=0)
    args = parser.parse_args()
    try:
        report = lookup(args.domain, args.query, limit=args.limit, offset=args.offset)
    except ValueError as e:
        parser.error(str(e))
    if args.json:
        print(json.dumps(report, ensure_ascii=False, indent=2))
    else:
        for r in report['results']:
            print(f"{r['kind']} {r['id']} · {r['title']} · PDF p. {r['page']} · {r['certainty']}")
            print(f"  {r['path']} · {r['source']}")
            for k, v in r.items():
                if k == 'feature_records':
                    print(f"  {v['total']} records · {v['by_status']} · {v['by_kind']} · {v['lookup']}")
                    print(f"  {v['scope']}")
                    for item in v['sample']:
                        pair = '/'.join(filter(None, (item['hex'], item['to'])))
                        print(f"    {pair} · {item['kind']} · {item['status']} · {item['path']}")
                elif k not in ('kind', 'id', 'title', 'source', 'page', 'path', 'certainty') and v not in (None, '', []):
                    print(f'  {k} = {v}')
        n = len(report['results'])
        print(f"{n} shown of {report['total']} matches (offset {args.offset})")
    return 0 if report['results'] else 1


if __name__ == '__main__':
    sys.exit(main())
