"""Reconcile the two frozen S03 readings of the p70 terrain chart against the scan."""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re

import pymupdf

from campaign.split import DIGEST, check_source

BASE = Path('data/terrain-review')
PDF = Path('source/CampaignNorthAfrica.pdf')
SEPTEMBER = Path('data/external/september-1979.json')
COLUMNS = ('label', 'nonmotorized', 'motorized', 'breakdown', 'barrage',
           'anti_armor', 'close_assault', 'stacking')
GROUPS = (COLUMNS[1:3], COLUMNS[4:7])
# P70 terminology only. The chart does not expand CPA.
UNITS = (None, 'Capability Point', 'Capability Point', 'Breakdown Point',
         'Column Shift(s)', 'Column Shift(s)', 'Column Shift(s)', 'stacking space')
NOTES = tuple(str(n) for n in range(1, 14))
MARK = re.compile(r'\[([1-9]|1[0-3])\]')


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f'duplicate JSON key {key}')
        result[key] = value
    return result


def load(path):
    raw = path.read_bytes()
    return json.loads(raw, object_pairs_hook=unique), sha256(raw).hexdigest()


def fields(record, reader):
    """Compare at printed positions. Never join by label or drop an empty slot."""
    scan = reader == 'scan'
    expected = {'headers', 'legend', 'rows', 'notes'}
    if not scan:
        expected.update(('reader', 'source_sha256', 'page', 'uncertainties'))
        require(record['reader'] == reader and record['page'] == 70 and
                record['source_sha256'] == DIGEST, f'{reader}: wrong source or reader')
    require(set(record) == expected and len(record['rows']) == 28 and
            len(record['legend']) == 5 and set(record['notes']) == set(NOTES),
            f'{reader}: incomplete packet')
    headers = record['headers']
    require(len(headers) == (10 if scan else 8), f'{reader}: incomplete headers')
    values = {}
    for column, leaf in zip(COLUMNS, headers[-8:], strict=True):
        if scan:
            for title, members in zip(headers[:2], GROUPS):
                if column in members:
                    leaf = f'{title}: {leaf}'
        values[f'header.{column}'] = leaf
    for n, row in enumerate(record['rows'], 1):
        cells = row if scan else row['cells']
        require(isinstance(cells, list) and len(cells) == 8 and cells[0],
                f'{reader}: incomplete row {n}')
        if not scan:
            require(set(row) == {'label', 'cells'} and row['label'] == cells[0],
                    f'{reader}: label mismatch in row {n}')
        for col, text in zip(COLUMNS, cells):
            values[f'r{n:02}.{col}'] = text
    values.update((f'legend.{i}', text) for i, text in enumerate(record['legend'], 1))
    values.update((f'note.{i}', record['notes'][i]) for i in NOTES)
    for key, value in values.items():
        require(isinstance(value, str) and value.strip() == value and
                value.casefold() not in ('unknown', 'illegible', '?') and
                (value or key.startswith('r')), f'{reader}: unknown or invalid {key}')
    return values


def fingerprint(value):
    return sha256(json.dumps(value, sort_keys=True, ensure_ascii=False).encode()).hexdigest()


def comparison(review, readers):
    readings = {k: fields(readers[k], k) for k in 'ab'}
    scan = fields(review['scan'], 'scan')
    require(fingerprint(review['scan']) == review['scan_reading_sha256'],
            'changed scan reading, reopen findings')
    questions = {f'{key}.{i}': text for key in 'ab'
                 for i, text in enumerate(readers[key]['uncertainties'], 1)}
    differences = {key for key, text in scan.items()
                   if any(r[key] != text for r in readings.values())}
    findings, covered = {}, set()
    for name, finding in review['findings'].items():
        require(finding['status'] in ('open', 'scan-reading') and finding['reason'].strip()
                and finding['fields'], f'invalid finding {name}')
        source = finding.get('uncertainty')
        report = dict(status=finding['status'], reason=finding['reason'], fields={})
        if source:
            require(source in questions, f'unknown uncertainty {source}')
            report['uncertainty'] = {source: questions.pop(source)}
        for key in finding['fields']:
            require((key in differences or source) and key not in covered,
                    f'unsupported or duplicate finding {key}')
            covered.add(key)
            report['fields'][key] = dict(a=readings['a'][key], b=readings['b'][key],
                                         scan=scan[key])
        findings[name] = report
    require(not questions, f'unexamined uncertainties {questions}')
    require(not differences - covered, f'unexamined differences {sorted(differences - covered)}')
    return findings


def grid(scan, findings):
    attachments = {n: [] for n in NOTES}
    issues = {key: name for name, item in findings.items() for key in item['fields']}

    def slot(key, text):
        mark = MARK.search(text)
        bare = MARK.sub('', text)
        require('[' not in bare and ']' not in bare and len(MARK.findall(text)) <= 1,
                f'invalid superscript {key}')
        kind = {'': 'blank', '-': 'dash', '<': 'continuation', '0': 'zero'}.get(bare, 'print')
        item = dict(kind=kind, literal=text)
        if mark:
            item['note'] = mark[1]
            attachments[mark[1]].append(key)
        if key in issues:
            item['finding'] = issues[key]
            if findings[issues[key]]['status'] == 'open':
                item.update(kind='unresolved', literal=None)
        return item

    headers = {col: slot(f'header.{col}', text)
               for col, text in zip(COLUMNS, scan['headers'][2:], strict=True)}
    for column, unit in zip(COLUMNS, UNITS):
        headers[column]['unit'] = unit
    rows = {}
    for n, cells in enumerate(scan['rows'], 1):
        row_id = f'r{n:02}'
        row = rows[row_id] = {}
        start = None
        for column, text in zip(COLUMNS, cells, strict=True):
            key = f'{row_id}.{column}'
            cell = row[column] = slot(key, text)
            if cell['kind'] == 'continuation':
                require(start and start != 'label', f'orphan continuation {key}')
                cell['from'] = f'{row_id}.{start}'
            else:
                start = column if cell['kind'] == 'print' else None
    require(all(attachments.values()), 'unattached note')
    notes = {k: dict(text=scan['notes'][k], attached_to=v) for k, v in attachments.items()}
    return headers, rows, notes


def later_lead(scan):
    index, _ = load(SEPTEMBER)
    entry, = [e for e in index['entries'] if e['id'] == 'sep1979-021']
    require(index['source_id'] == 'spi-sep1979' and entry['target'] == '8.37' and
            entry['local_anchors'] == ['rule-8-37', 'chart-8-37', 'rule-8-46'],
            'changed September reference')
    require(scan['source_id'] == 'spi-sep1979-scan' and scan['target'] == '8.37'
            and (scan['page'], scan['column']) == (1, 2), 'changed correction scan reference')
    retyping = dict(index=str(SEPTEMBER), entry_sha256=fingerprint(entry),
                    source_id=index['source_id'], source_sha256=index['sha256'], entry=entry)
    return dict(adopted=False, scan=scan, retyping=retyping,
                compare=[key for proposal in scan['proposals'] for key in proposal['compare']],
                rule_pages={'rule-8-37': 14, 'chart-8-37': 70, 'rule-8-46': 15})


def build(base=BASE):
    review, digest = load(base / 'resolutions.json')
    readers = {}
    for key in 'ab':
        readers[key], actual = load(base / 'readers' / f'{key}.json')
        require(actual == review['reader_sha256'][key], f'changed reading {key}, reopen review')
    findings = comparison(review, readers)
    check_source(PDF)
    with pymupdf.open(PDF) as doc:
        image, = doc[69].get_images()
        stream = sha256(doc.xref_stream_raw(image[0])).hexdigest()
    scan = review['scan']
    headers, rows, notes = grid(scan, findings)
    counts = Counter(cell['kind'] for row in rows.values() for cell in row.values())
    return dict(task='S03', chart='8.37', title='TERRAIN EFFECTS CHART',
                status='provisional transcription, interpretation pending',
                source=dict(pdf=str(PDF), page=70, sha256=DIGEST, image_stream_sha256=stream,
                            revision=review['source_revision'], reader_sha256=review['reader_sha256'],
                            resolutions_sha256=digest),
                coverage=dict(data_rows=27, group_rows=1, slots=sum(counts.values()),
                              kinds=counts, note_marks=sum(len(x['attached_to']) for x in notes.values())),
                groups=[dict(title=title, columns=list(cols))
                        for title, cols in zip(scan['headers'][:2], GROUPS)],
                headers=headers, row_groups={'r23': ['r24', 'r25', 'r26']}, rows=rows,
                legend=scan['legend'], notes=notes, findings=findings, later_lead=later_lead(review['correction_scan']))


def query(chart, row=None, column=None, note=None):
    """Return direct attachments separately from neighboring labels and headers."""
    rows = chart['rows']
    if row:
        rows = {k: r for k, r in rows.items() if k == row or
                MARK.sub('', r['label']['literal']).casefold() == row.casefold()}
        require(len(rows) == 1, f'unknown row {row}')
    keys = set()
    if note:
        require(note in chart['notes'], f'unknown note {note}')
        keys.update(chart['notes'][note]['attached_to'])
    else:
        for rid in rows:
            for col in ([column] if column else COLUMNS):
                keys.add(f'{rid}.{col}')
    slots = {}
    for key in sorted(keys):
        rid, col = key.split('.')
        if rid == 'header':
            slots[key] = chart['headers'][col]
            continue
        cell = rows[rid][col]
        slots[key] = dict(row=rows[rid]['label']['literal'], header=chart['headers'][col],
                          cell=cell)
        if 'from' in cell:
            slots[key]['origin'] = rows[rid][cell['from'].split('.')[1]]
    for key in list(keys):
        rid, col = key.split('.')
        keys.add(f'header.{col}')
        if rid != 'header':
            keys.add(f'{rid}.label')
    notes = {k: v for k, v in chart['notes'].items() if keys.intersection(v['attached_to'])}
    keys.update(f'note.{k}' for k in notes)
    return dict(chart=chart['chart'], status=chart['status'], source=chart['source'],
                groups=[g for g in chart['groups'] if any(f'header.{c}' in keys for c in g['columns'])],
                slots=slots, notes=notes, findings={k: v for k, v in chart['findings'].items()
                                                   if keys.intersection(v['fields'])},
                later_lead=chart['later_lead'] if keys.intersection(chart['later_lead']['compare']) else None)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--write', action='store_true')
    mode.add_argument('--check', action='store_true')
    mode.add_argument('--note', choices=NOTES)
    mode.add_argument('--row')
    mode.add_argument('--lead', action='store_true')
    mode.add_argument('--findings', action='store_true')
    parser.add_argument('--column', choices=COLUMNS)
    parser.add_argument('--strict', action='store_true', help='fail if any slots remain unresolved')
    args = parser.parse_args()
    if args.column and (args.write or args.check or args.lead or args.findings or args.note):
        parser.error('--column is only valid alone or with --row')
    try:
        chart = build()
        path = BASE / 'chart.json'
        expected = (json.dumps(chart, ensure_ascii=False, indent=2) + '\n').encode()
        if args.write:
            path.write_bytes(expected)
        else:
            require(path.read_bytes() == expected, f'stale {path}')
        result = chart['coverage']
        if args.row is not None or args.column or args.note:
            require(args.row != '', 'empty row')
            result = query(chart, args.row, args.column, args.note)
        elif args.lead:
            result = chart['later_lead']
        elif args.findings:
            result = chart['findings']
        print(json.dumps(result, ensure_ascii=False, indent=2))
        if args.strict and any(f['status'] == 'open' for f in chart['findings'].values()):
            parser.exit(1, 'Open scan findings remain. See --findings.\n')
    except (OSError, KeyError, ValueError, TypeError, AttributeError) as exc:
        parser.error(str(exc))


if __name__ == '__main__':
    main()
