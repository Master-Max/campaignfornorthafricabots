import json
from pathlib import Path
import unittest

from campaign.rule_inventory import (
    OUTPUT, differences, inventory, markers, reading_pages, sections, source_lines, spans,
)


class RuleInventoryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pages, cls.parts = inventory()

    def test_generated_records_and_exact_coverage(self):
        for name, rows in [('pages', self.pages), ('spans', self.parts),
                           ('sections', list(sections(self.parts)))]:
            self.assertEqual(rows, [json.loads(line) for line in
                                    (OUTPUT / f'{name}.jsonl').read_text().splitlines()])
        index = json.loads(Path('data/rules/index.json').read_text())
        self.assertEqual([s['anchor'] for s in self.parts if 'anchor' in s],
                         [r['anchor'] for r in index])
        self.assertEqual([p['page'] for p in self.pages], list(range(1, 91)))
        for page, _, copy in reading_pages(Path('data')):
            lines = [i for s in self.parts if s['page'] == page
                     for i in range(s['text'], s['end']+1) if i in copy]
            self.assertEqual(lines, list(copy), page)

    def test_substitutions_and_leads(self):
        self.assertEqual(sum(s['kind'] == 'contents' for s in self.parts), 385)
        self.assertEqual({s['section'] for s in self.parts if s['kind'] == 'contents'},
                         {str(i) for i in range(1, 66)})
        self.assertEqual([s['after'] for s in self.parts if s['page'] == 74 and 'after' in s],
                         ['rule-54-14'])
        self.assertEqual([s['printed_number'] for s in self.parts if 'printed_number' in s],
                         ['42.7', '42.8', '42.81', '42.82'])
        self.assertEqual(sum(len(s.get('counter', [])) for s in self.parts), 9)
        self.assertEqual([s['page'] for s in self.parts if s['kind'].startswith('combat-example')],
                         [25, 26])
        self.assertEqual([s['kind'] for s in self.parts if s.get('number') == '12.0'],
                         ['contents', 'rule', 'addendum'])

    def test_dropped_line_duplicate_paragraph_and_reflow(self):
        source = list(source_lines('Begin this rule.\n\f\nNever omit this exception.\nEnd this rule.'))
        missing, = differences(source, {4: 'Begin this rule. End this rule.'})
        self.assertEqual((missing['kind'], missing['column'], missing['ocr']), ('ocr-gap', 2, 3))
        duplicate, = differences(source, {4: 'Begin this rule. Never omit this exception.',
                                           5: 'Never omit this exception. End this rule.'})
        self.assertEqual(duplicate['kind'], 'copy-gap')
        self.assertEqual(list(differences(list(source_lines('Ammuni-\ntion.')), {1: 'Ammunition.'})), [])

    def test_unmatched_and_duplicate_markers(self):
        source = list(source_lines('[1.0] Title\n[1.0] Duplicate\n[1.12 Broken\n[1.3] End'))
        headings = [{'number': n} for n in ('1.0', '1.2', '1.3')]
        extra = markers(4, source, headings)
        self.assertEqual([r['number'] for r in extra], ['1.0', '1.12'])
        self.assertNotIn('ocr', headings[1])
        self.assertEqual(headings[2]['ocr'], 4)

    def test_broken_index_target_fails(self):
        row = dict(line=5, number='1.0', anchor='rule-1-0', kind='rule')
        with self.assertRaisesRegex(ValueError, 'TXT target'):
            spans(4, {5: '[2.0] Wrong section'}, [row], None)
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            spans(4, {5: '[1.0] Title'}, [row, row], None)
