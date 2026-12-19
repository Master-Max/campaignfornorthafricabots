"""Assemble the complete reading copies and query their source-linked blocks."""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import re

from campaign.rule_inventory import HEADING, reading_pages, spans

DATA = Path('data')
OUTPUT = DATA / 'rulebook'
PDF = 'source/CampaignNorthAfrica.pdf'
INDEXED = {'rule', 'addendum', 'chart'}
SPLITS = {'combat-example': 'combat example', 'designers-notes': 'designer’s notes'}
LABELS = {'heading': 'Supplemental heading', 'text': 'Supplemental text',
          'figure': 'Editorial figure description', 'print-note': 'Editorial print note'}


def read_briefs(directory, anchors):
    """Reject duplicate keys, including repeats hidden inside a single JSON object."""
    briefs = {}

    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result or key in briefs:
                raise ValueError(f'Duplicate brief for {key} in {path}')
            if key not in anchors or not isinstance(value, str) or not value.strip():
                raise ValueError(f'Invalid brief for {key} in {path}')
            result[key] = value
        return result

    for path in sorted(directory.glob('*.json')):
        batch = json.loads(path.read_text(), object_pairs_hook=unique)
        if not isinstance(batch, dict):
            raise ValueError(f'Expected a brief object in {path}')
        briefs.update({key: (value, str(path)) for key, value in batch.items()})
    return briefs


def source_parts(index, data):
    """Partition page text in print order, preserving internal blank lines and tables."""
    by_page = defaultdict(list)
    for row in index:
        by_page[row['page']].append(row)
    previous = None
    for page, stem, copy in reading_pages(data):
        rows = by_page[page]
        if any(row['category'] != stem for row in rows):
            raise ValueError(f'Wrong category on page {page}')
        indexed = {row['line'] for row in rows}
        for line, value in copy.items():
            # The numbering example on the cover is not an operative case.
            if HEADING.match(value) and line not in indexed and (page, value) != (1, '[6.53]'):
                raise ValueError(f'Unindexed heading on page {page}, line {line}')
        covered = []
        for part in spans(page, copy, rows, previous):
            if part['kind'] == 'rule':
                previous = part
            start, end = part['text'], part['end']
            lines = range(start, end + 1)
            covered.extend(i for i in lines if i in copy)
            text = '\n'.join(copy.get(i, '') for i in lines)
            yield part, stem, text
        if covered != list(copy):
            raise ValueError(f'Incomplete or overlapping text spans on page {page}')


def parent_id(row, anchors):
    section, case = row['number'].split('.')
    if case == '0':
        return None
    parent = f'{section}-{case[0] if len(case) == 2 else "0"}'
    # Limited Intelligence was introduced by the addenda, including its subcases.
    if f'rule-{parent}' in anchors:
        return f'rule-{parent}'
    if f'addendum-{parent}' in anchors:
        return f'addendum-{parent}'
    raise ValueError(f'Missing parent for {row["anchor"]}')


def blocks(index, parts, evidence, charts, briefs):
    """Group candidate leads only. Page and line locators preserve physical order."""
    anchors = {row['anchor']: row for row in index}
    if len(anchors) != len(index):
        raise ValueError('Duplicate anchor in rule index')
    if list(anchors) != [r['id'] for r in evidence]:
        raise ValueError('Evidence and rule anchors differ')
    if list(anchors) != [p['anchor'] for p, _, _ in parts if 'anchor' in p]:
        raise ValueError('Missing, duplicate or misordered anchor in reading copies')
    if list(dict.fromkeys(p['page'] for p, _, _ in parts)) != list(range(1, 91)):
        raise ValueError('Expected PDF pages 1 through 90 in order')
    statuses = {r['id']: r['status'] for r in evidence}
    numbers = defaultdict(list)
    for row in index:
        numbers[row['number']].append(row['anchor'])
    catalog = defaultdict(list)
    for page in charts:
        for item in page['items']:
            number = item['number']
            if number:
                base = re.sub(r'[A-Za-z]+$', '', number)
                catalog[base].append(dict(number=number, title=item['title'], page=page['page'],
                                          pdf=page['source']))
    records = {}
    for part, stem, text in parts:
        page, line, kind = part['page'], part['text'], part['kind']
        location = dict(page=page, pdf=f'{PDF}#page={page}', file=f'data/rules/{stem}.txt',
                        line=line, end=part['end'])
        if kind == 'lead':
            record = records[part['after']]
            location.update(candidate=True, offset=len(record['text']) + 2)
            record['spans'].append(location)
            record['text'] += '\n\n' + text
            continue
        anchor = part.get('anchor', f'block-p{page:03}-l{line}')
        number = part.get('number')
        record = dict(anchor=anchor, kind=kind, number=number, section=part['section'])
        if kind in INDEXED:
            row = anchors[anchor]
            summary, source = briefs.get(anchor, (None, None))
            record.update(title=row['title'], printed_number=row.get('printed_number'),
                          parent=parent_id(row, anchors),
                          related=[k for k in numbers[number] if k != anchor],
                          charts=catalog[number], markdown=f'data/rules/{stem}.md#{anchor}',
                          evidence_status=statuses[anchor], summary=summary, summary_source=source)
        elif kind == 'contents':
            record['target'] = next(k for k in numbers[number] if k.startswith('rule-'))
        record.update(spans=[location], text=text)
        records[anchor] = record
    return list(records.values())


def attach_supplements(directory, records):
    """Keep readings outside the base text and bind each to its original TXT line."""
    owners = {}
    for row in records:
        for span in row['spans']:
            for line in range(span['line'], span['end'] + 1):
                owners[span['page'], line] = (row, Path(span['file']).stem)
    insertions = defaultdict(list)
    seen = set()
    for path in sorted(directory.glob('*.json')):
        batch = json.loads(path.read_text())
        if not isinstance(batch, list):
            raise ValueError(f'Expected a supplement array in {path}')
        for entry, note in enumerate(batch, 1):
            if not isinstance(note, dict) or note.keys() != {'page', 'line', 'position', 'kind', 'text'}:
                raise ValueError(f'Invalid supplement fields at {path} entry {entry}')
            page, line, position = note['page'], note['line'], note['position']
            if (type(page) is not int or type(line) is not int or (page, line) not in owners
                    or position not in ('before', 'after') or note['kind'] not in LABELS
                    or not isinstance(note['text'], str) or not note['text'].strip()):
                raise ValueError(f'Invalid supplement or line at {path} entry {entry}')
            identity = (page, line, position, note['kind'], note['text'])
            if identity in seen:
                raise ValueError(f'Duplicate supplement at {path} entry {entry}')
            seen.add(identity)
            owner, stem = owners[page, line]
            item = dict(**note, editorial=note['kind'] in ('figure', 'print-note'),
                        source=str(path), entry=entry)
            owner.setdefault('supplements', []).append(item)
            insertions[stem, line, position].append(item)
    for row in records:
        if 'supplements' in row:
            row['supplements'].sort(key=lambda n: (n['page'], n['line'], n['position'] == 'after'))
    return insertions


def attach_joins(directory, records):
    """Bind a source reader's narrow finding to one specific continuation."""
    joins = {}
    for i, row in enumerate(records):
        first = records[i - 1] if i else None
        if (row['kind'] == 'combat-example-lead'
                or (row['kind'] == 'designers-notes' and first and first['kind'] == 'designers-notes')):
            # Preserve both existing bookmarks and keep these splits outside the rule count.
            if not first or first['kind'] not in SPLITS:
                raise ValueError('Missing first part of unnumbered material')
            first['continuation_to'] = row['anchor']
            row['continuation_from'] = first['anchor']
            span = row['spans'][0]
            span['join'] = {'status': 'unchecked'}
            joins[span['page']] = (first, span)
        for span in row['spans'][1:]:
            span['candidate'] = True
            span['join'] = {'status': 'unchecked'}
            joins[span['page']] = (row, span)
    for path in sorted(directory.glob('*.json')):
        batch = json.loads(path.read_text())
        if not isinstance(batch, list):
            raise ValueError(f'Expected an array of continuation checks in {path}')
        for entry, check in enumerate(batch, 1):
            if (not isinstance(check, dict) or set(check) != {'page', 'anchor', 'status', 'evidence'}
                    or type(check['page']) is not int or check['page'] not in joins
                    or check['status'] not in ('confirmed', 'disputed')
                    or not isinstance(check['evidence'], str) or not check['evidence'].strip()):
                raise ValueError(f'Invalid continuation check at {path} entry {entry}')
            row, span = joins[check['page']]
            if row['anchor'] != check['anchor'] or span['join']['status'] != 'unchecked':
                raise ValueError(f'Wrong or duplicate continuation at {path} entry {entry}')
            if 'candidate' in span:
                span['candidate'] = check['status'] != 'confirmed'
            span['join'] = dict(status=check['status'], evidence=check['evidence'],
                                source=str(path), entry=entry)
    return joins


def join_label(row, span, md=False):
    check = span['join']
    split = 'continuation_to' in row
    section = (f'the {SPLITS[row["kind"]]} on p. {row["spans"][0]["page"]}'
               if split else f'§{row["number"]}')
    label = ('Block split ' if split else 'Join ') + check['status']
    if md:
        section = f'[{section}](#{row["anchor"]})'
        if 'source' in check:
            label = f'[{label}](../../{check["source"]})'
    prefix = 'Continuation' if split or check['status'] == 'confirmed' else 'Possible continuation'
    description = f'{prefix} of {section} · {label}'
    return f'*{description}*' if md else f'[{description}]'


def annotated(lines, stem, start, insertions, md=False):
    """Apply before/after annotations without shifting the coordinates of later ones."""
    for i, line in enumerate(lines, start):
        for position in ('before', 'after'):
            if position == 'after':
                yield line
            for note in insertions.get((stem, i, position), []):
                label = LABELS[note['kind']]
                text = note['text']
                if md:
                    target = f'../../{note["source"]}'
                    text = '\n> '.join(escape(part) for part in text.split('\n'))
                    if note['editorial']:
                        text = f'> **[{label}]({target})** — {text}'
                    else:
                        prefix = '### ' if note['kind'] == 'heading' else ''
                        text = f'{prefix}[{text}]({target})'
                elif note['editorial']:
                    text = f'[{label}] {text}'
                yield f'\n{text}\n'


def escape(line):
    """Keep punctuation literal, especially list markers, footnotes and inequalities."""
    if line.startswith('    '):  # Preserve fixed-width tables as indented code.
        return line
    line = re.sub(r'([\\`*_~<>\[\]|&$])', r'\\\1', line)
    return re.sub(r'^(\d*)([.)+#=\-])(?=\s|$)', r'\1\\\2', line)


def markdown(parts, records, insertions, joins):
    by_id = {r['anchor']: r for r in records}
    output = ['# The Campaign for North Africa', '',
              'Reading copy · PDF pages 1–90 · [Sources and limits](../../docs/rulebook.md) · '
              '[Plain text](rulebook.txt) · [Full records](blocks.jsonl)', '',
              'Check readings against the scan. The at-press amendments remain separate. '
              'Continuation checks cover only the indicated page joins.', '',
              '[Getting started](#page-1) · [Land contents](#page-2) · [Addenda](#addendum-3-1) · '
              '[Credits](#page-47) · [Air and logistics contents](#page-48) · '
              '[Reference sheets](#page-70) · [Scenarios](#rule-59-0) · [Notes](#page-89)', '']
    page_seen = None
    for part, stem, text in parts:
        page, line, kind = part['page'], part['text'], part['kind']
        if page != page_seen:
            output.extend([f'<a id="page-{page}"></a>', '',
                           f'## [PDF page {page}](../../{PDF}#page={page})', ''])
            page_seen = page
        lines = [escape(s) for s in text.split('\n')]
        if kind == 'lead':
            output.extend([join_label(*joins[page], md=True), ''])
        else:
            anchor = part.get('anchor', f'block-p{page:03}-l{line}')
            record = by_id[anchor]
            if anchor == 'addendum-27-52':  # Forward old OCR links to the printed clarification.
                output.extend(['<a id="addendum-27-32"></a>', ''])
            output.extend([f'<a id="{anchor}"></a>', ''])
            if 'continuation_to' in record:
                target = record['continuation_to']
                dest = by_id[target]['spans'][0]['page']
                lines[0] = f'### {lines[0]}\n\n[Second part on p. {dest}](#{target})'
            elif 'continuation_from' in record:
                output.extend([join_label(*joins[page], md=True), ''])
            elif kind == 'contents':
                link = f'[{lines[0]}](#{record["target"]})'
                lines[0] = f'**{link}**' if part['number'].endswith('.0') else link
            elif kind in INDEXED:
                case = record['number'].split('.')[1]
                label = lines[0]
                if kind == 'rule' and len(case) == 2:
                    lines[0] = f'**{label}**'
                else:
                    lines[0] = ('### ' if case == '0' else '#### ') + label
                links = [f'[{by_id[k]["kind"].capitalize()} §{record["number"]}](#{k})'
                         for k in record['related']]
                links.extend(f'[Chart {c["number"]}, p. {c["page"]}](../../{c["pdf"]})'
                             for c in record['charts'])
                for span in record['spans'][1:]:
                    action = 'Continues' if not span['candidate'] else 'Possible continuation'
                    dest = span['page']
                    links.append(f'[{action} on p. {dest}](#page-{dest})')
                if links:
                    lines[0] += '\n\n' + ' · '.join(links)
        output.extend(annotated(lines, stem, line, insertions, md=True))
        output.append('')
    return compact(output)


def compact(lines):
    return re.sub(r'\n{3,}', '\n\n', '\n'.join(lines))


def render(data=DATA):
    index = json.loads((data / 'rules/index.json').read_text())
    evidence = json.loads((data / 'evidence/index.json').read_text())['records']
    charts = json.loads((data / 'charts/index.json').read_text())
    briefs = read_briefs(data / 'rule-briefs', {r['anchor'] for r in index})
    parts = list(source_parts(index, data))
    records = blocks(index, parts, evidence, charts, briefs)
    stems = dict.fromkeys(stem for _, stem, _ in parts)
    insertions = attach_supplements(data / 'rule-corrections/supplements', records)
    joins = attach_joins(data / 'rule-corrections/joins', records)
    labels = {f'PDF page {page}': join_label(*join) for page, join in joins.items()}
    plain = []
    for stem in stems:
        lines = (data / 'rules' / f'{stem}.txt').read_text().split('\n')
        for value in annotated(lines, stem, 1, insertions):
            plain.append(value)
            if value in labels:
                plain.extend(['', labels[value]])
    return {'rulebook.txt': compact(plain), 'rulebook.md': markdown(parts, records, insertions, joins),
            'blocks.jsonl': ''.join(encode(r) + '\n' for r in records)}


def encode(record):
    return json.dumps(record, ensure_ascii=False, separators=(',', ':'))


def matches(row, rule=None, section=None, page=None):
    if rule:
        if rule == 'addendum-27-32' and row['anchor'] == 'addendum-27-52':
            return True
        return (rule in (row['anchor'], row.get('continuation_from'), row.get('continuation_to'))
                or (row['kind'] in INDEXED and row['number'] == rule))
    if section:
        return row['section'] == section and row['kind'] != 'contents'
    return any(s['page'] == page for s in row['spans'])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--write', action='store_true')
    mode.add_argument('--check', action='store_true')
    mode.add_argument('--rule', metavar='NUMBER_OR_ANCHOR')
    mode.add_argument('--section', choices=[str(i) for i in range(1, 66)], metavar='1..65')
    mode.add_argument('--page', type=int, choices=range(1, 91), metavar='1..90')
    parser.add_argument('--json', action='store_true', help='Emit matching JSON Lines records.')
    args = parser.parse_args()
    if args.rule is not None or args.section or args.page:
        found = False
        with (OUTPUT / 'blocks.jsonl').open() as stream:
            for line in stream:
                row = json.loads(line)
                if not matches(row, args.rule, args.section, args.page):
                    continue
                found = True
                if args.json:
                    print(line, end='')
                else:
                    pages = ', '.join(str(s['page']) for s in row['spans'])
                    print(f'{row["anchor"]} · PDF {pages}')
                    for span in row['spans'][1:]:
                        print(join_label(row, span))
                    if 'continuation_from' in row:
                        print(f'Continued from {row["continuation_from"]} · '
                              f'block split {row["spans"][0]["join"]["status"]}')
                    if row.get('summary'):
                        print('Draft summary —', row['summary'])
                    print(row['text'])
                    for note in row.get('supplements', []):
                        print(f'[{LABELS[note["kind"]]}, p. {note["page"]}, '
                              f'{note["position"]} line {note["line"]}] {note["text"]}')
                    print()
        return 0 if found else 1
    outputs = render()
    for name, content in outputs.items():
        path = OUTPUT / name
        if args.write:
            OUTPUT.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
        elif args.check and (not path.exists() or path.read_bytes() != content.encode()):
            parser.error(f'{path} is stale. Rebuild with --write.')
    records = [json.loads(line) for line in outputs['blocks.jsonl'].splitlines()]
    counts = Counter(r['kind'] for r in records)
    indexed = sum(counts[k] for k in INDEXED)
    summaries = sum(bool(r.get('summary')) for r in records)
    supplements = sum(len(r.get('supplements', [])) for r in records)
    joins = Counter(s['join']['status'] for r in records for s in r['spans'][1:])
    if args.check and summaries != indexed:
        parser.error(f'Missing draft summaries for {indexed - summaries} indexed anchors.')
    print(f'{len(records)} blocks, {indexed} indexed, {summaries} draft summaries, '
          f'{supplements} supplements')
    print('Rule joins — ' + ', '.join(f'{joins[k]} {k}' for k in ('confirmed', 'disputed', 'unchecked')))
    for row in records:
        if 'continuation_from' in row:
            span = row['spans'][0]
            print(f'Unnumbered block split on p. {span["page"]} — {span["join"]["status"]}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
