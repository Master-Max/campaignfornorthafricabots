import json
import shutil
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from campaign import rules


class RuleCorrectionTests(unittest.TestCase):
    def setUp(self):
        temporary = TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.output = Path(temporary.name) / 'rules'
        self.output.mkdir()
        self.corrections = self.output.parent / 'rule-corrections'
        self.corrections.mkdir()
        for name in ('legends.txt', 'reference-source.txt'):
            shutil.copyfile(rules.ROOT / name, self.output / name)
        self.enterContext(patch.object(rules, 'ROOT', self.output))

    def write(self, rows, filename='004-004.json'):
        (self.corrections / filename).write_text(json.dumps(rows), encoding='utf-8')

    def build(self):
        rules.build(corrections=self.corrections)
        return {p.name: p.read_bytes() for p in self.output.iterdir()}

    def test_shared_line_numbers_and_deterministic_rebuild(self):
        before = self.build()
        # Edits use original offsets, even if the first inserts another copy
        # of the second target. Line 8 in credits and reference is inside a
        # multiline paragraph. Both have a different page and Markdown offset.
        long = 'simulation; ' * 200 + '½'
        self.write([
            dict(page=4, line=7, old='The Campaign', new=long),
            dict(page=4, line=7, old='simulation;', new='edition;'),
            dict(page=47, line=8, old='Martin Goldberger', new='TEST CREDIT'),
            dict(page=70, line=8, old='Clear', new='TEST TABLE'),
        ], '004-070.json')
        self.write([dict(page=4, line=7, old='Libya and Egypt', new='TEST AREA')])
        last = before['credits.txt'].decode().splitlines()
        self.write([dict(page=47, line=len(last), old=last[-1], new='')], '047-047.json')
        after = self.build()
        self.assertEqual(after, self.build())
        self.assertEqual(after['credits.txt'].decode().splitlines()[-1], '')
        self.assertEqual(before['index.json'], after['index.json'])
        for name, content in after.items():
            self.assertEqual(len(content.splitlines()), len(before[name].splitlines()), name)
        for stem, n, phrase in [('land', 7, long), ('land', 7, 'TEST AREA'),
                                ('land', 7, 'edition;'), ('credits', 8, 'TEST CREDIT'),
                                ('reference', 8, 'TEST TABLE')]:
            line = after[stem + '.txt'].decode().splitlines()[n - 1]
            self.assertIn(phrase, line)
            self.assertIn(line, after[stem + '.md'].decode().splitlines())

    def test_bad_targets_do_not_write_partial_output(self):
        before = self.build()
        self.write([dict(page=4, line=7, old='Libya', new='TEST AREA')])
        for page, line, old in [(47, 3, 'PDF page 47'), (70, 5, 'Terrain Effects Chart'),
                                (71, 8, 'Clear'), (70, 8, 'missing'), (70, 999999, 'Clear')]:
            with self.subTest(page=page, line=line):
                self.write([dict(page=page, line=line, old=old, new='test')], '047-071.json')
                with self.assertRaisesRegex(ValueError, '047-071.json entry 1'):
                    self.build()
                self.assertEqual(before, {p.name: p.read_bytes() for p in self.output.iterdir()})

    def test_multiple_edits_on_original_text(self):
        line = 'The plain text'
        for edits in [
            [('a', 'plain', 'new'), ('b', 'new', 'other')],
            [('a', 'plain', 'new'), ('b', 'plain', 'new')],
            [('a', 'plain', 'new'), ('b', 'in text', 'other')],
            [('a', 'e', 'more')],
            [('a', 'The', 'PDF page 7')],
            [('a', 'The', '[8.21]')],
            [('a', 'plain', '<a id="rule-8-21"></a>')],
        ]:
            with self.subTest(edits=edits), self.assertRaises(ValueError):
                rules.correct_line(line, edits)
        with self.assertRaisesRegex(ValueError, 'exactly one'):
            rules.correct_line('aaa', [('a', 'aa', 'x')])
        edits = [('a', 'text', 'plain'), ('b', 'The plain ', 'text ')]
        self.assertEqual(rules.correct_line(line, edits), 'text plain')
        self.assertEqual(rules.correct_line(line, reversed(edits)), 'text plain')

    def test_reject_bad_records(self):
        row = dict(page=4, line=7, old='Libya', new='test')
        for invalid in [row, [None], [{}], [dict(row, extra='field')], [dict(row, line=0)],
                        [dict(row, line=True)], [dict(row, page=4.0)], [dict(row, page=5)],
                        [dict(row, old='')], [dict(row, old='a\rb')], [dict(row, new=None)],
                        [dict(row, new='\n')], [dict(row, new='test\u2028')]]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                self.write(invalid)
                rules.load_corrections(self.corrections)
        path = self.corrections / '004-004.json'
        path.write_text('[{"page":4,"page":4,"line":7,"old":"x","new":"y"}]')
        with self.assertRaisesRegex(ValueError, 'Duplicate field'):
            rules.load_corrections(self.corrections)
