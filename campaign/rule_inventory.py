"""Build and query the S02 source comparison queue. No review status is assigned."""
import argparse
from collections import Counter, defaultdict
from difflib import SequenceMatcher
from hashlib import sha256
import json
from pathlib import Path
import re

from campaign.rules import clean, marker

DATA = Path('data')
OUTPUT = DATA / 'rule-inventory'
CONTENTS = {2, 3, 48, 49}
SUBSTITUTIONS = {**dict.fromkeys(CONTENTS, 'contents'),
                 **dict.fromkeys(range(7, 10), 'legends'),
                 **dict.fromkeys(range(70, 74), 'reference')}
# Explicit reading-copy boundaries. Do not attach these blocks to the preceding case.
BREAKS = {
    11: [('In the Land Game, the Players deal', 'land-introduction', '5')],
    25: [('AN EXAMPLE OF COMBAT', 'combat-example', '15')],
    45: [('The following addenda to the rules', 'addenda-introduction', None),
         ('COUNTER ADDENDA', 'counter-addenda', None)],
    65: [('The Logistics Game allows', 'logistics-introduction', '48')],
    89: [('DESIGNER’S NOTES', 'designers-notes', None)],
    90: [('BIBLIOGRAPHY FOR CNA', 'bibliography', None)],
}
LEADS = {1: ('orientation', None), 26: ('combat-example-lead', '15'),
         46: ('counter-addenda', None), 47: ('credits', None),
         50: ('air-introduction', '33'), 73: ('locations', None), 90: ('designers-notes', None)}
CUES = {
    'example': re.compile(r'\bexamples?\b', re.I),
    'note': re.compile(r'\bnotes?\b', re.I),
    'diagram': re.compile(r'\b(?:diagrams?|illustrations?|figures?|sample units|unit type symbols|'
                          r'counter summary|informational marker summary)\b', re.I),
    'counter': re.compile(r'Counter Section Nr[.,]'),
}
# Deliberately broader than rules.CASE. Includes missing delimiters and common OCR damage.
CANDIDATE = re.compile(r'^[^\w§$]{0,5}([0-9§$]{1,3}\s*[.:,]\s*\d{1,3})(?=\s|[]})|,.]|$)')
HEADING = re.compile(r'^\[(\d+\.\d+)\]')
TOC = re.compile(r'^(\d+\.\d+)  ')


def source_lines(raw):
    """Physical LF line numbers, counting each form-feed separator as one line."""
    column = 1
    for line, value in enumerate(raw.split('\n'), 1):
        if value == '\f':
            column += 1
        elif value.strip():
            yield line, column, value.strip()


def markers(page, source, headings, contents=False):
    """Match in order and once only, retaining the observed token before normalization."""
    raw = []
    for line, column, value in source:
        text = clean(value)
        parsed = None if contents else marker(page, text)
        match = CANDIDATE.match(text) or CANDIDATE.match(value)
        if not (parsed or match):
            continue
        token = match[1] if match else text.split()[0]
        number = parsed[0] if parsed else re.sub(r'\s+', '', token).translate(
            str.maketrans('§$,:', '55..'))
        raw.append((number, line, column, token))
    # Keep out-of-order matches visible even when a unique number identifies a row.
    aligned = SequenceMatcher(None, [x[0] for x in raw], [x['number'] for x in headings],
                              autojunk=False)
    used = set()
    for i, j, count in aligned.get_matching_blocks():
        for k in range(count):
            number, line, column, token = raw[i+k]
            used.add(i+k)
            headings[j+k].update(ocr=line, column=column)
            if token != number:
                headings[j+k]['raw_number'] = token
    for heading in headings:
        if 'ocr' in heading:
            continue
        candidates = [i for i, item in enumerate(raw) if i not in used and item[0] == heading['number']]
        if len(candidates) == 1:
            i, = candidates
            used.add(i)
            _, line, column, token = raw[i]
            heading.update(ocr=line, column=column, raw_number=token, reordered=True)
    return [dict(number=n, ocr=line, column=col, raw_number=token)
            for i, (n, line, col, token) in enumerate(raw) if i not in used]


def differences(source, copy):
    """Find substantial unmatched runs in both directions after paragraph reflow."""
    def words(rows):
        return [(token, line, col) for line, col, value in rows
                for token in re.findall(r'[^\W_]+', value.casefold())]
    raw = words(source)
    txt = words((line, None, value) for line, value in copy.items())
    diff = SequenceMatcher(None, [w[0] for w in raw], [w[0] for w in txt])
    for op, i, j, a, b in diff.get_opcodes():
        if op == 'equal':
            continue
        left = ''.join(w[0] for w in raw[i:j])
        right = ''.join(w[0] for w in txt[a:b])
        if left == right:  # split words
            continue
        for kind, run, other, pos, delta in (
            ('ocr-gap', raw[i:j], txt, a, len(left) - len(right)),
            ('copy-gap', txt[a:b], raw, i, len(right) - len(left)),
        ):
            if not run or (delta < 12 and not (op != 'replace' and delta >= 6)):
                continue
            start, end = run[0][1], run[-1][1]
            near = other[min(pos, len(other)-1)] if other else (None, None, None)
            if kind == 'ocr-gap':
                yield dict(kind=kind, ocr=start, end=end, column=run[0][2], near_text=near[1])
            else:
                yield dict(kind=kind, text=start, end=end, near_ocr=near[1], column=near[2])


def prose(page, source, copy):
    """Separate the prose adjacent to replaced figures, including the p7 column jump."""
    if page == 7:
        def position(prefix):
            return next(i for i, row in enumerate(source) if row[2].startswith(prefix))
        source = (source[:position('mation out of harm')+1]
                  + source[position('For those Players'):position('which partially overlays')+1]
                  + source[position('[4.2]'):position('[4.21]')])
        stop = next(i for i, s in copy.items() if s.startswith('[4.21]'))
        copy = {i: s for i, s in copy.items() if i < stop and not s.startswith('Map diagram')}
    elif page == 9:
        start = next(i for i, row in enumerate(source) if row[2].startswith('[4.25]'))
        source = source[start:]
        start = next(i for i, s in copy.items() if s.startswith('[4.25]'))
        copy = {i: s for i, s in copy.items() if i >= start}
    elif page in SUBSTITUTIONS:
        return []
    return list(differences(source, copy))


def reading_pages(data):
    for chunk in json.loads((data / 'chunks.json').read_text())['chunks']:
        if chunk['first'] > 90:
            continue
        stem = chunk['category']
        lines = (data / 'rules' / f'{stem}.txt').read_text().split('\n')
        starts = [(int(m[1]), i) for i, line in enumerate(lines, 1)
                  if (m := re.fullmatch(r'PDF page (\d+)', line))]
        if [p for p, _ in starts] != list(range(chunk['first'], chunk['last']+1)):
            raise ValueError(f'Page boundaries differ in {stem}')
        for (page, start), (_, stop) in zip(starts, starts[1:] + [(None, len(lines)+1)]):
            yield page, stem, {i: lines[i-1] for i in range(start+1, stop) if lines[i-1].strip()}


def spans(page, copy, rows, previous):
    starts = {}
    for row in rows:
        line, number = row['line'], row['number']
        if line in starts or not copy.get(line, '').startswith(f'[{number}]'):
            raise ValueError(f'Wrong or duplicate TXT target for {row["anchor"]}')
        starts[line] = dict(kind=row['kind'], number=number, anchor=row['anchor'],
                            section=number.split('.')[0])
        if 'printed_number' in row:
            starts[line]['printed_number'] = row['printed_number']
    for prefix, kind, section in BREAKS.get(page, []):
        line, = [i for i, s in copy.items() if s.startswith(prefix)]
        starts[line] = dict(kind=kind, section=section)
    if page in CONTENTS:
        for line, value in copy.items():
            if m := TOC.match(value):
                starts[line] = dict(kind='contents', number=m[1], section=m[1].split('.')[0])
            elif value in ('Designer’s Notes', 'Bibliography'):
                starts[line] = dict(kind='contents-tail', section=None)
    if min(copy) not in starts:
        if page in LEADS or page in CONTENTS:
            kind, section = LEADS.get(page, ('contents-lead', None))
            starts[min(copy)] = dict(kind=kind, section=section)
        elif previous:
            starts[min(copy)] = dict(kind='lead', after=previous['anchor'], section=previous['section'])
        else:
            starts[min(copy)] = dict(kind='lead', section=None)
    result = []
    for line, value in copy.items():
        if line in starts:
            result.append(dict(page=page, text=line, **starts[line]))
        span = result[-1]
        span['end'] = line
        for cue, pattern in CUES.items():
            if pattern.search(value):
                span.setdefault(cue, []).append(line)
    return result


def inventory(data=DATA):
    rules = data / 'rules'
    index = json.loads((rules / 'index.json').read_text())
    by_page = defaultdict(list)
    seen = set()
    for row in index:
        if row['anchor'] in seen:
            raise ValueError(f'Duplicate anchor {row["anchor"]}')
        seen.add(row['anchor'])
        by_page[row['page']].append(row)
    hashes = json.loads((data / 'ocr/index.json').read_text())['pages']
    pages, items = [], []
    previous = None
    for page, stem, copy in reading_pages(data):
        path = data / 'ocr' / f'{page:03}.txt'
        raw = path.read_bytes()
        if not raw.strip() or sha256(raw).hexdigest() != hashes[path.name]:
            raise ValueError(f'Unmatched OCR cache on page {page}')
        source = list(source_lines(raw.decode()))
        rows = by_page[page]
        if any(r['category'] != stem for r in rows):
            raise ValueError(f'Wrong index category on page {page}')
        parts = spans(page, copy, rows, previous)
        headings = [s for s in parts if 'number' in s]
        if [s['anchor'] for s in parts if 'anchor' in s] != [r['anchor'] for r in rows]:
            raise ValueError(f'Wrong index order on page {page}')
        for s in parts:
            if s['kind'] == 'rule':
                previous = s
        extra = markers(page, source, headings, page in CONTENTS)
        indexed = {r['line'] for r in rows}
        scan = dict(page=page, file=stem, mode=SUBSTITUTIONS.get(page, 'prose'),
                    columns=raw.count(b'\f')+1, lines=len(copy), indexed=len(rows),
                    unmatched_ocr=extra,
                    unmatched_text=[i for i, v in copy.items() if HEADING.match(v) and i not in indexed],
                    no_marker=[s['text'] for s in headings if 'ocr' not in s],
                    reordered=[s['text'] for s in headings if s.get('reordered')],
                    differences=prose(page, source, copy))
        pages.append(scan)
        items.extend(parts)
    if [p['page'] for p in pages] != list(range(1, 91)) or sum(p['indexed'] for p in pages) != len(index):
        raise ValueError('Incomplete page or index coverage')
    return pages, items


def sections(items):
    for n in range(1, 66):
        parts = [s for s in items if s['section'] == str(n)]
        yield dict(section=str(n), pages=sorted({s['page'] for s in parts}),
                   counts=dict(Counter(s['kind'] for s in parts)),
                   **{cue: sum(len(s.get(cue, [])) for s in parts) for cue in CUES})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--write', action='store_true')
    mode.add_argument('--check', action='store_true')
    mode.add_argument('--page', type=int, choices=range(1, 91), metavar='1..90')
    mode.add_argument('--section', choices=[str(n) for n in range(1, 66)], metavar='1..65')
    args = parser.parse_args()
    pages, items = inventory()
    summary = list(sections(items))
    if args.page or args.section:
        selected = [s for s in items if (s['page'] == args.page if args.page else s['section'] == args.section)]
        for page in pages:
            parts = [s for s in selected if s['page'] == page['page']]
            if parts:
                print(json.dumps(page, ensure_ascii=False))
                for part in parts:
                    print(json.dumps(part, ensure_ascii=False))
        return
    for name, records in [('pages', pages), ('spans', items), ('sections', summary)]:
        path = OUTPUT / f'{name}.jsonl'
        content = ''.join(json.dumps(r, ensure_ascii=False, separators=(',', ':'))+'\n' for r in records)
        if args.write:
            OUTPUT.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
        elif args.check and (not path.exists() or path.read_text() != content):
            parser.error(f'{path} is stale. Run with --write.')
    print(dict(Counter(s['kind'] for s in items)))
    print(dict(Counter(d['kind'] for p in pages for d in p['differences'])))
    print({k: sum(len(p[k]) for p in pages) for k in ('unmatched_ocr', 'unmatched_text', 'no_marker', 'differences')})
    print({k: sum(len(s.get(k, [])) for s in items) for k in CUES})


if __name__ == '__main__':
    main()
