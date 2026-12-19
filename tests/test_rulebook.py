from collections import defaultdict
import json
from pathlib import Path
import re
import tempfile
import unittest

from campaign.rule_inventory import reading_pages
from campaign.rulebook import (
    DATA, INDEXED, LABELS, OUTPUT, annotated, attach_joins, attach_supplements, blocks, escape, matches,
    read_briefs, render, source_parts,
)


class CombinedRulebookTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.index = json.loads((DATA / 'rules/index.json').read_text())
        cls.rows = [json.loads(line) for line in (OUTPUT / 'blocks.jsonl').read_text().splitlines()]
        cls.by_id = {row['anchor']: row for row in cls.rows}

    def test_rebuild_matches_all_formats(self):
        for name, content in render().items():
            self.assertEqual((OUTPUT / name).read_bytes(), content.encode(), name)

    def test_every_source_line_once_and_in_order(self):
        pages = list(reading_pages(DATA))
        stems = dict.fromkeys(stem for _, stem, _ in pages)
        files = {f'data/rules/{stem}.txt': (DATA / 'rules' / f'{stem}.txt').read_text()
                 for stem in stems}
        plain = (OUTPUT / 'rulebook.txt').read_text()
        self.assertNotIn('\n\n\n', plain)
        by_page = {p: f'data/rules/{stem}.txt' for p, stem, _ in pages}
        additions = defaultdict(list)
        for row in self.rows:
            for note in row.get('supplements', []):
                label = f'[{LABELS[note["kind"]]}] ' if note['editorial'] else ''
                key = (by_page[note['page']], note['line'], note['position'])
                additions[key].append(label + note['text'])
        self.assertEqual(sum(map(len, additions.values())), 123)
        expected_plain = []
        for path, text in files.items():
            for line, value in enumerate(text.splitlines(), 1):
                expected_plain.extend(additions.get((path, line, 'before'), []))
                if value:
                    expected_plain.append(value)
                expected_plain.extend(additions.get((path, line, 'after'), []))
        actual = [line for line in plain.splitlines() if line and
                  not line.startswith(('[Continuation of ', '[Possible continuation of '))]
        self.assertEqual(actual, expected_plain)
        lines = {path: text.splitlines() for path, text in files.items()}
        self.assertEqual([p for p, _, _ in pages], list(range(1, 91)))
        expected = [(p, i, value) for p, _, copy in pages for i, value in copy.items()]
        observed = []
        for row in self.rows:
            sections = []
            for i, span in enumerate(row['spans']):
                page, start, stop = span['page'], span['line'], span['end']
                self.assertEqual(span['pdf'], f'source/CampaignNorthAfrica.pdf#page={page}')
                piece = lines[span['file']][start-1:stop]
                sections.append('\n'.join(piece))
                if i:
                    self.assertEqual(span['candidate'], span['join']['status'] != 'confirmed')
                    self.assertTrue(row['text'][span['offset']:].startswith(sections[-1]))
                observed.extend((page, n, v) for n, v in enumerate(piece, start) if v.strip())
            self.assertEqual(row['text'], '\n\n'.join(sections), row['anchor'])
        self.assertEqual(sorted(observed), expected)
        self.assertEqual([r['anchor'] for r in self.rows if r['kind'] in INDEXED],
                         [r['anchor'] for r in self.index])
        self.assertEqual(len(self.by_id), len(self.rows))

    def test_markdown_navigation_and_literal_text(self):
        md = (OUTPUT / 'rulebook.md').read_text()
        self.assertNotIn('\n\n\n', md)
        self.assertNotIn('Supplemental heading', md)
        self.assertIn('### [THE LAND GAME](../../data/rule-corrections/supplements/', md)
        ids = re.findall(r'^<a id="([^"]+)"></a>$', md, re.M)
        self.assertEqual(len(ids), len(set(ids)))
        aliases = {'addendum-27-32'}
        self.assertEqual(set(ids), set(self.by_id) | aliases | {f'page-{i}' for i in range(1, 91)})
        self.assertEqual([i for i in ids if i in self.by_id], list(self.by_id))
        self.assertFalse(set(re.findall(r'\]\(#([^)]+)\)', md)) - set(ids))
        self.assertEqual(re.findall(r'^## \[PDF page (\d+)\]', md, re.M), list(map(str, range(1, 91))))
        self.assertEqual(escape('1. *a* <b> [c](d)'), r'1\. \*a\* \<b\> \[c\](d)')
        self.assertEqual(escape('    A   |  B'), '    A   |  B')

    def test_map_scales_stay_with_their_sources(self):
        expected = 'Geographical Section, General Staff No 4076. 1:100,000\n\nWorld (Africa). 1:1,000,000'
        self.assertIn(expected, self.by_id['block-p090-l81']['text'])
        for suffix in ('txt', 'md'):
            for path in (DATA / 'rules' / f'campaign-notes.{suffix}', OUTPUT / f'rulebook.{suffix}'):
                self.assertIn(expected, path.read_text(), path)

    def test_cross_file_cases_addenda_and_charts(self):
        get = self.by_id.__getitem__
        self.assertEqual([s['page'] for s in get('rule-54-14')['spans']], [69, 74])
        self.assertIn('in any segment of an OpStage', get('rule-54-14')['text'])
        self.assertNotIn('Terrain Effects Chart', get('rule-54-14')['text'])
        self.assertEqual([s['page'] for s in get('rule-64-74')['spans']], [88, 89])
        self.assertIn('17 points', get('rule-64-74')['text'])
        for anchor in ('rule-56-33', 'rule-56-34'):
            self.assertEqual(get(anchor)['parent'], 'rule-56-3')
        for anchor in ('rule-64-74', 'rule-64-75'):
            self.assertEqual(get(anchor)['parent'], 'rule-64-7')
        self.assertEqual(get('addendum-3-61')['parent'], 'addendum-3-6')
        self.assertEqual([r['anchor'] for r in self.rows if matches(r, rule='27.52')],
                         ['rule-27-52', 'addendum-27-52'])
        self.assertEqual([r['anchor'] for r in self.rows if matches(r, rule='addendum-27-32')],
                         ['addendum-27-52'])
        self.assertEqual(get('rule-12-0')['related'], ['addendum-12-0'])
        self.assertEqual(get('rule-8-37')['related'], ['chart-8-37'])
        self.assertEqual(get('rule-7-2')['charts'][0]['page'], 97)
        self.assertEqual(get('rule-47-7')['printed_number'], '42.7')
        self.assertEqual([r['kind'] for r in self.rows if matches(r, rule='12.0')],
                         ['rule', 'addendum'])
        self.assertEqual([r['kind'] for r in self.rows if matches(r, rule='addendum-12-0')],
                         ['addendum'])
        self.assertTrue(matches(get('rule-54-14'), page=74))
        self.assertTrue(matches(get('rule-56-34'), section='56'))
        self.assertEqual({r['kind'] for r in self.rows if matches(r, page=46)}, {'counter-addenda'})
        for row in self.rows:
            if row.get('parent'):
                self.assertIn(row['parent'], self.by_id)
            if row.get('target'):
                self.assertEqual(self.by_id[row['target']]['number'], row['number'])

    def test_reject_duplicate_missing_and_unindexed_anchors(self):
        with self.assertRaisesRegex(ValueError, 'Duplicate anchor'):
            blocks(self.index * 2, [], [], [], {})
        evidence = [{'id': r['anchor']} for r in self.index]
        parts = list(source_parts(self.index, DATA))
        with self.assertRaisesRegex(ValueError, 'Missing'):
            blocks(self.index, [p for p in parts if p[0].get('anchor') != 'rule-1-0'],
                   evidence, [], {})
        with self.assertRaisesRegex(ValueError, 'Unindexed heading'):
            list(source_parts(self.index[1:], DATA))

    def test_supplement_placement_provenance_and_validation(self):
        rows = [{'spans': [dict(page=4, file='data/rules/land.txt', line=5, end=7)]}]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / '004.json'
            before = dict(page=4, line=5, position='before', kind='heading', text='Land')
            after = dict(page=4, line=5, position='after', kind='figure', text='Map *key*')
            path.write_text(json.dumps([after, before]))
            insertions = attach_supplements(root, rows)
            self.assertEqual([n['entry'] for n in rows[0]['supplements']], [2, 1])
            self.assertEqual([n['editorial'] for n in rows[0]['supplements']], [False, True])
            self.assertEqual(list(annotated(['[1.0]'], 'land', 5, insertions)),
                             ['\nLand\n', '[1.0]',
                              '\n[Editorial figure description] Map *key*\n'])
            self.assertIn(r'Map \*key\*', list(annotated(['[1.0]'], 'land', 5, insertions, True))[-1])
            for change in (dict(page=5), dict(line=4), dict(kind='unknown'), dict(position='above')):
                path.write_text(json.dumps([before | change]))
                with self.assertRaisesRegex(ValueError, 'Invalid supplement'):
                    attach_supplements(root, rows)

    def test_source_checked_joins_and_unnumbered_links(self):
        checks = {(r['anchor'], span['page']): span['join']
                  for r in self.rows for span in r['spans'][1:]}
        self.assertEqual(len(checks), 54)
        for first, second in [('block-p025-l2387', 'block-p026-l2409'),
                              ('block-p089-l31', 'block-p090-l77')]:
            self.assertEqual(self.by_id[first]['continuation_to'], second)
            self.assertEqual(self.by_id[second]['continuation_from'], first)
            for key in first, second:
                self.assertEqual([r['anchor'] for r in self.rows if matches(r, rule=key)],
                                 [first, second])
            span = self.by_id[second]['spans'][0]
            self.assertEqual(span['join']['status'], 'confirmed')
            self.assertIn('Original split report', span['join']['evidence'])
            self.assertIn('Lead check', span['join']['evidence'])
            self.assertIn(second, span['join']['evidence'])
            checks[first, span['page']] = span['join']
        self.assertEqual(len(checks), 56)
        for ext in ('md', 'txt'):
            text = (OUTPUT / f'rulebook.{ext}').read_text()
            self.assertEqual(text.count('Join confirmed'), len(checks))
        source = {}
        for path in (DATA / 'rule-corrections/joins').glob('*.json'):
            for i, row in enumerate(json.loads(path.read_text()), 1):
                source[row['anchor'], row['page']] = dict(status=row['status'], evidence=row['evidence'],
                                                          source=str(path), entry=i)
        self.assertEqual(source, checks)

    def test_no_inferred_join_approval(self):
        span = dict(page=74, candidate=True)
        rows = [dict(anchor='rule-54-14', kind='rule', spans=[dict(page=69), span])]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            attach_joins(root, rows)
            self.assertEqual(span['join'], {'status': 'unchecked'})
            self.assertTrue(span['candidate'])
            path = root / '074.json'
            item = dict(page=74, anchor='rule-54-14', status='disputed', evidence='Disagreement')
            path.write_text(json.dumps([item]))
            attach_joins(root, rows)
            self.assertEqual(span['join']['status'], 'disputed')
            self.assertTrue(span['candidate'])
            for change in (dict(anchor='rule-54-15'), dict(page=70), dict(status='verified')):
                path.write_text(json.dumps([item | change]))
                with self.assertRaisesRegex(ValueError, 'continuation'):
                    attach_joins(root, rows)
            path.write_text(json.dumps([item, item]))
            with self.assertRaisesRegex(ValueError, 'duplicate'):
                attach_joins(root, rows)

    def test_draft_summary_join_and_validation(self):
        self.assertEqual(sum(r['kind'] in INDEXED for r in self.rows), 1765)
        for row in self.rows:
            if row['kind'] in INDEXED:
                self.assertTrue(row['summary'] and row['summary_source'], row['anchor'])
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            keys = {'rule-3-0'}
            self.assertEqual(read_briefs(root, keys), {})
            first, other = root / '01-03.json', root / '03-04.json'
            for value in ('[]', '{"other":"?"}', '{"rule-3-0":null}', '{"rule-3-0":"  "}',
                          '{"rule-3-0":"a","rule-3-0":"b"}'):
                first.write_text(value)
                with self.assertRaises(ValueError):
                    read_briefs(root, keys)
            first.write_text('{"rule-3-0":"Draft."}')
            self.assertEqual(read_briefs(root, keys)['rule-3-0'], ('Draft.', str(first)))
            other.write_text(first.read_text())
            with self.assertRaisesRegex(ValueError, 'Duplicate brief'):
                read_briefs(root, keys)
