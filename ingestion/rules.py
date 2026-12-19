"""Build searchable rule texts and a case concordance from the page OCR cache."""
from pathlib import Path
import json
import re

ROOT = Path('data/rules')
OUTLINE = dict(line.split(' ', 1) for line in (ROOT / 'outline.txt').read_text().splitlines())
# The contents on pp. 48–49 and the printed rule headings differ. Preserve
# both readings, including the title inherited by each indexed subcase.
BODY_TITLES = OUTLINE | {
    '34.6': 'AIRCRAFT CHARACTERISTICS CHARTS',  # p. 52
    '38.1': 'READYING AIRCRAFT',                # p. 54
    '39.4': 'NIGHT MISSION',                   # p. 56
    '46.0': 'ANTI-AIRCRAFT FIRE (FLAK)',       # p. 64
    '54.3': 'THE COMMONWEALTH RAILROAD: Supplies',  # p. 74
    '60.0': 'SCENARIO GROUP ONE: The Italians',     # p. 77
}
# Misread leading digits and closing brackets. Only change case markers, never
# embedded references. A pair with a prefix disambiguates two similar markers.
FIXES = {
    5: {'3.28': '3.21'}, 13: {'17.0': '7.0'}, 16: {'9.14': '9.11'},
    17: {'16.14': '10.14'},
    18: {'18.26': '10.26', '20.29': '10.29', '20.33': '10.33', '16.34': '10.34'},
    19: {'14.12': '11.12', '14.31': '11.31'}, 22: {'45.13': '15.13'},
    23: {'415.34': '15.34'}, 24: {'18.75': '15.75'}, 28: {'47.51': '17.51'},
    29: {'419.14': '19.14', '49.24': '19.24'}, 32: {'26.64': '20.64'},
    34: {'24.43': '21.43'}, 41: {'28.46': '29.46'},
    42: {'36.34': '30.34', '36.56': '30.56', '36.57': '30.57'},
    45: {'27.32': '27.52'},  # Pipeline clarification, right column, OCR line 203.
    75: {'53.24': '55.24', '35.3': '55.3', '86.12': '56.12',
         '86.14': '56.14', '36.24': '56.24', '86.27': '56.27', '86.32': '56.32'},
    76: {'89.11': '59.11'}, 78: {'69.36': '60.36'}, 87: {'63.31': '63.81'},
}
# The four printed 42.x markers on p. 65 conflict with the contents on p. 49.
PRINTED = {'47.7': '42.7', '47.8': '42.8', '47.81': '42.81', '47.82': '42.82'}
CASE = re.compile(r'^[({\[]*([0-9§$]{1,3}[.:,][0-9]{1,2})[]})|]\.?\s*(.*)$')


def clean(line):
    line = re.sub(r"^\s*(?:\S{1,2} +){0,1}(?= {5,})", '', line).strip()
    line = re.sub(r'\s{4,}[|;/!:.,]+$', '', line)
    line = re.sub(r'^[-(](?=\[|\{)', '', line)
    return line.replace('[20.761 ', '[20.76] ').replace('‘‘', '“').replace('’’', '”')


def marker(page, line):
    match = CASE.match(line)
    if not match or (')' in line.split()[0]
                     and not (line.startswith('(') and ').' not in line and match[2][:1].isupper())):
        return None
    number = match[1].translate(str.maketrans('§$,:', '55..'))
    value = FIXES.get(page, {}).get(number, number)
    for prefix, corrected in {
            34: {'[21.35] Captured': '21.55'},
            38: {'[25.14] Each level': '25.11'},
            44: {'[32.43] The Commonwealth': '32.45', '[32.53] Motorization Points are used': '32.51'},
            52: {'[34.74] The aircraft': '34.71'},
            64: {'[47.13] All': '47.11'},
            81: {'[61.44] Axis Land': '61.41'},
    }.get(page, {}).items():
        if line.startswith(prefix):
            value = corrected
    if page == 65:
        value = {v: k for k, v in PRINTED.items()}.get(value, value)
    return value, match[2]


def cases(page, raw):
    for line in raw.splitlines():
        line = clean(line)
        m = marker(page, line)
        yield line, m


def reference():
    import csv

    def fixed_table(name):
        with Path(f'data/{name}.csv').open() as f:
            rows = list(csv.reader(f))
        widths = [max(map(len, col)) for col in zip(*rows, strict=True)]
        return '\n'.join('    ' + '  '.join(v.ljust(w) for v, w in zip(row, widths)).rstrip()
                         for row in rows)

    source = (ROOT / 'reference-source.txt').read_text()
    return source.format(terrain=fixed_table('terrain'), locations=fixed_table('locations')).split('\n---\n')


def body_lines(page, raw):
    # Trim scan margins, including the printed page numbers (which restart).
    if 7 <= page <= 9:
        legends = (ROOT / 'legends.txt').read_text().split('\n---\n')
        if page == 7:
            # Top-right text continues 4.1 above the wide map diagram.
            before = raw.split('mation out of harm’s way.')[0] + 'mation out of harm’s way.'
            setup = raw[raw.index('For those Players'):raw.index('etc.).', raw.index('For those Players'))+6]
            counters = raw[raw.index('[4.2]'):raw.index('[4.21]')]
            raw = (before.replace('Mae es ee ieee Scale ae ee ee amen', '') + '\n'
                   + setup.replace('Oixx', '01xx') + '\nMap diagram (west to east): A B C D E.\n'
                   + counters + legends[0])
        elif page == 8:
            raw = '8\n' + legends[1]
        else:
            raw = legends[2] + '\n' + raw[raw.index('[4.25]'):].replace('‘A unit', 'A unit')
    lines = raw.splitlines()
    if page not in {9, 21, 23, 25, 27, 29}:
        lines = lines[1:]
    if page >= 50 and lines and lines[0].isdigit():
        lines = lines[1:]
    for line, m in cases(page, '\n'.join(lines)):
        if re.search(r'[A-Z ]{60,}', ' '.join(line.split())):
            continue
        if line and line not in {'i', 'I', 'l', 'SSS Sh aii an a Saha sR'} and re.search(r'\w', line):
            yield line, m


def heading_length(title, lines):
    # Only consume heading continuations that improve the match to the contents.
    from difflib import SequenceMatcher
    def key(s):
        return re.sub('[^A-Z0-9]', '', s.upper())
    return max(range(1, len(lines)+1),
               key=lambda i: SequenceMatcher(None, key(title), key(''.join(lines[:i]))).ratio())


def reflow(lines):
    paragraph = ''
    for line in lines:
        label = re.match(r'^(?:[A-Za-z]|[IVX]+|\d{1,2})[.)] |^(?:Example|Note|Exception):', line)
        table = re.search(r'\S {3,}\S', line) and re.search(r'\d', line)
        if table or line.isupper() or label or paragraph.endswith(('.', '!', '?', ':', '.”')):
            if paragraph:
                yield paragraph
                paragraph = ''
        if table:
            yield '    ' + line
        elif line.isupper():
            yield line
        else:
            line = ' '.join(line.split())
            for typo, correction in {
                    'incltides': 'includes', 'the rest of the.': 'the rest of the',
                    'one. Water point': 'one Water point', 'in-the desert': 'in the desert',
                    'doa lot': 'do a lot', 'tules.': 'rules.', 'xo personnel': 'no personnel',
                    'feontinued from page 22]': '[continued from page 22]',
                    'a// times': 'all times', 'at.a': 'at a', 'NorthAfrica': 'North Africa',
                    ' ina ': ' in a ', ' toa ': ' to a ', 'fwo weeks': 'two weeks',
                    '“slices’?': '“slices”', '‘real’?': '“real”',
            }.items():
                line = line.replace(typo, correction)
            if paragraph.endswith('-') and line[0].islower() and not re.search(
                    r'(?i)\b(non|anti|off|self|air|all|well|half|to|two|one|three|game)-$', paragraph):
                paragraph = paragraph[:-1] + line
            elif paragraph.endswith('-') and line[0].isalpha():
                paragraph += line
            else:
                paragraph = (paragraph + ' ' + line).strip()
    if paragraph:
        yield paragraph


# Scan-checked prose corrections after reflow. None identifies the continuation
# before the page's first case. Keep the OCR and printed cross-references intact.
PROSE_FIXES = {
    (13, '7.0'): {"of a ' given army": 'of a given army'},
    (13, '7.11'): {'‘“‘Initiative”': '“Initiative”'},
    (13, '7.12'): {'two “‘turns”’ in a row': 'two “turns” in a row'},
    (13, '7.14'): {
        'were to rolla ‘': 'were to roll a ‘',
        'Commonwealth total of ‘47 (3 + 1 = 4)': 'Commonwealth total of ‘4’ (3 + 1 = 4)',
        "Declaration Phase, ' whether": 'Declaration Phase, whether',
    },
    (13, '7.15'): {'usually predetermined, Check': 'usually predetermined. Check'},
    (14, '8.15'): {'in ““Contact”': 'in “Contact”'},
    (14, '8.17'): {'CPA’s of fen or less': 'CPA’s of ten or less'},
    (14, '8.21'): {
        'Cases 6.26, me 8.17, and 8.23': 'Cases 6.26, 8.17, and 8.23',
        'for a//actions it performs': 'for all actions it performs',
    },
    (14, '8.22'): {
        'at that time is ‘ completed': 'at that time is completed',
        'until a@// movement has ceased': 'until all movement has ceased',
    },
    (14, '8.23'): {'regardless of - the number of CP’s': 'regardless of the number of CP’s'},
    (14, '8.24'): {
        'expend fwo CP’s to break “Contact’?': 'expend two CP’s to break “Contact”',
        'an “Engaged”’ result': 'an “Engaged” result',
    },
    (14, '8.31'): {
        'range from % CP for roads (for motorized units)':
            'range from ½ CP for roads (for motorized units)',
    },
    (14, '8.32'): {'is onaroad or track': 'is on a road or track'},
    (14, '8.33'): {'Track if must move': 'Track it must move'},
    (14, '8.41'): {
        '“guards’?': '“guards”',
        'like _ fingers': 'like fingers',
        'Allunits expend': 'All units expend',
        'Road Breakdown Rate (% BP)': 'Road Breakdown Rate (½ BP)',
        'impassable at ail points': 'impassable at all points',
    },
    (15, None): {'it is still 4% BP).': 'it is still ½ BP).'},
    (15, '8.42'): {
        'move ‘“‘up”’ an escarpment': 'move “up” an escarpment',
        '(i.€., cross an escarpment': '(i.e., cross an escarpment',
    },
    (15, '8.44'): {
        'only ona Road': 'only on a Road',
        'zo motorized unit': 'no motorized unit',
        'support /oaded camels': 'support loaded camels',
    },
    (15, '8.46'): {'“‘desert”': '“desert”'},
    (15, '8.47'): {'some’ roads': 'some roads'},
}


def prose(page, number, lines):
    fixes = PROSE_FIXES.get((page, number), {})
    for paragraph in reflow(lines):
        for raw, reading in fixes.items():
            paragraph = paragraph.replace(raw, reading)
        yield paragraph


def blocks(page, raw):
    """Yield (number, title, kind, paragraphs) without losing page boundaries."""
    if 70 <= page <= 73:
        for chunk in re.split(r'(?m)(?=^\[\d+\.)', raw.strip()):
            if not chunk:
                continue
            parts = chunk.strip().split('\n\n')
            m = marker(page, parts[0])
            if m:
                yield *m, 'chart', parts[1:]
            else:
                yield None, '', '', parts
        return
    if page in {2, 3, 48, 49}:
        start, end = {2: (1, 19), 3: (19, 33), 48: (33, 45), 49: (45, 66)}[page]
        titles = [f'{n}  {title}' for n, title in OUTLINE.items()
                  if start <= int(n.split('.')[0]) < end and n != '3.6']
        if page == 48:
            titles[:0] = ['Air & Logistics Games · Rules of Play and Scenarios',
                          'Copyright © 1979, Simulations Publications, Inc., New York, N.Y., 10010']
        if page == 49:
            titles.extend(['Designer’s Notes', 'Bibliography'])
        yield None, '', '', titles
        return
    if page in {1, 47}:
        if page == 1:
            raw = raw.replace('THE he', 'THE CAMPAIGN FOR NORTH AFRICA').replace('[6.  53]', '[6.53]')
        yield None, '', '', [p.strip() for p in raw.strip().split('\n\n') if p.strip()]
        return
    groups = [(None, [])]
    for line, m in body_lines(page, raw):
        if m:
            groups.append((m[0], [m[1]]))
        else:
            groups[-1][1].append(line)
    for number, lines in groups:
        if not number:
            yield None, '', '', list(prose(page, number, lines))
            continue
        kind = 'addendum' if page == 45 and not number.startswith('32.') else 'rule'
        if number in OUTLINE and (kind == 'rule' or number == '3.6'):
            title = BODY_TITLES[number]
            size = heading_length(title, lines[:5])
            if any('see charts' in s.lower() for s in lines[:size]):
                lines.insert(size, '(see Charts and Tables)')
            lines = lines[size:]
        else:
            title = BODY_TITLES.get(number, BODY_TITLES.get(number[:-1], ''))
        yield number, title, kind, list(prose(page, number, lines))


def _unique_fields(pairs):
    row = dict(pairs)
    if len(row) != len(pairs):
        raise ValueError('Duplicate field in rule correction')
    return row


def load_corrections(directory):
    """Group scan readings by PDF page and absolute line in its category TXT."""
    edits = {}
    for path in sorted(directory.glob('*.json')):
        match = re.fullmatch(r'([0-9]{3})-([0-9]{3})', path.stem)
        if not match or not 1 <= int(match[1]) <= int(match[2]) <= 90:
            raise ValueError(f'{path}: expected a PDF page range NNN-NNN.json in 001–090')
        rows = json.loads(path.read_text(encoding='utf-8'), object_pairs_hook=_unique_fields)
        if not isinstance(rows, list):
            raise ValueError(f'{path}: expected an array of rule corrections')
        for i, row in enumerate(rows, 1):
            source = f'{path} entry {i}'
            if not isinstance(row, dict) or row.keys() != {'page', 'line', 'old', 'new'}:
                raise ValueError(f'{source}: expected page, line, old and new')
            page, line = row['page'], row['line']
            if (type(page) is not int or not int(match[1]) <= page <= int(match[2])
                    or type(line) is not int or line < 1):
                raise ValueError(f'{source}: invalid page or line')
            old, new = row['old'], row['new']
            if (not isinstance(old, str) or not isinstance(new, str) or not old
                    or old == new or re.search(r'[\n\r\v\f\x1c-\x1e\x85\u2028\u2029]', old + new)):
                raise ValueError(f'{source}: expected distinct single-line strings and nonempty old')
            edits.setdefault((page, line), []).append((f'{source} (p. {page}, line {line})', old, new))
    return edits


def correct_line(text, edits):
    """Locate every edit in the unmodified line, then splice disjoint spans."""
    spans = []
    for source, old, new in edits:
        start = text.find(old)
        if start < 0 or text.find(old, start + 1) != -1:
            raise ValueError(f'{source}: expected exactly one occurrence of {old!r}')
        spans.append((start, start + len(old), source, new))
    pieces = []
    cursor = 0
    previous = None
    for start, end, source, new in sorted(spans):
        if start < cursor:
            raise ValueError(f'{source}: duplicate or overlapping edit with {previous}')
        pieces.extend((text[cursor:start], new))
        cursor, previous = end, source
    result = ''.join(pieces) + text[cursor:]
    heading = re.match(r'^\[\d+\.\d+[a-z]?\]', result)
    if (result.startswith('PDF page ') or '<a id=' in result
            or heading and not text.startswith(heading[0])):
        raise ValueError(f'{previous}: correction would introduce a heading or anchor')
    return result


def build(cache=Path('data/ocr'), corrections=Path('data/rule-corrections')):
    from campaign.ocr import cached, read_cache
    pages = read_cache(cache)
    for n in range(1, 91):
        if not cached(cache, pages, n):
            raise ValueError(f'OCR page {n} is missing or differs from its manifest')
    refs = reference()
    index = []
    pending = load_corrections(corrections)
    outputs = {}
    for part in json.loads(Path('data/chunks.json').read_text())['chunks']:
        name, start, end = part['category'], part['first'], part['last']
        if start > 90:
            break
        title = name.replace('-', ' ').title()
        md = [f'# {title}', '', '[Rulebook index](../../docs/rules.md)', '']
        txt = [title, '']
        targets = {}
        for page in range(start, end + 1):
            raw = refs[page-70] if 70 <= page <= 73 else (cache / f'{page:03}.txt').read_text()
            label = f'PDF page {page}'
            md.extend([f'## [{label}](../../source/CampaignNorthAfrica.pdf#page={page})', ''])
            txt.extend([label, ''])
            for number, heading, kind, paragraphs in blocks(page, raw):
                if number:
                    anchor = kind + '-' + number.replace('.', '-')
                    rec = dict(number=number, title=heading, category=name, page=page,
                               line=len(txt)+1, anchor=anchor, kind=kind)
                    primary = number in OUTLINE and (kind == 'rule' or number == '3.6')
                    label = f'[{number}]'
                    if primary or kind == 'chart':
                        label += ' ' + heading
                    elif kind == 'addendum':
                        label += ' Addendum'
                    if page == 65 and number in PRINTED:
                        rec['printed_number'] = PRINTED[number]
                        label += f' (printed as {PRINTED[number]})'
                    index.append(rec)
                    txt.extend([label, ''])
                    level = '###' if number.endswith('.0') else '####'
                    link = f'<a id="{anchor}"></a>'
                    if anchor == 'addendum-27-52':
                        # Keep pre-correction bookmarks without indexing a second addendum.
                        link += '<a id="addendum-27-32"></a>'
                    md.extend([link, '',
                               f'{level} {label}' if primary or kind == 'chart' else f'**{label}**', ''])
                for p in paragraphs:
                    if p.startswith('    ') and len(txt) > 1 and txt[-2].startswith('    '):
                        md.pop()
                        txt.pop()
                    # Map only shared body lines, never generated headings, anchors
                    # or page labels. Table spacing is determined before edits.
                    for line in p.splitlines():
                        key = (page, len(txt) + 1)
                        if key in pending:
                            targets[key] = len(md)
                        txt.append(line)
                        md.append(line)
                    txt.append('')
                    md.append('')
        # Strip the original trailing separators before applying edits. Even a
        # correction that clears the final line must preserve its line number.
        txt = '\n'.join(txt).rstrip().split('\n')
        md = '\n'.join(md).rstrip().split('\n')
        for key, md_index in targets.items():
            page, line = key
            patch = pending.pop(key)
            if line > len(txt) or not txt[line - 1].strip():
                raise ValueError(f'{patch[0][0]}: expected a nonblank body line')
            txt[line - 1] = md[md_index] = correct_line(txt[line - 1], patch)
        outputs[f'{name}.txt'] = '\n'.join(txt) + '\n'
        outputs[f'{name}.md'] = '\n'.join(md) + '\n'
    if pending:
        (page, line), patch = next(iter(pending.items()))
        raise ValueError(f'{patch[0][0]}: page {page}, line {line} is not a body line on that page')
    missing = OUTLINE.keys() - {r['number'] for r in index if r['kind'] != 'chart'}
    if missing:
        raise ValueError(f'Missing headings in OCR: {sorted(missing)}')
    outputs['index.json'] = json.dumps(index, indent=2, ensure_ascii=False) + '\n'
    for name, content in outputs.items():
        (ROOT / name).write_text(content, encoding='utf-8')


if __name__ == '__main__':
    build()
