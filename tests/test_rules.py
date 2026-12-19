import json
import re
import unittest
from pathlib import Path

from campaign.rules import OUTLINE, ROOT, blocks


class RulebookTests(unittest.TestCase):
    def setUp(self):
        self.entries = json.loads((ROOT / 'index.json').read_text())

    def test_index_targets(self):
        seen = set()
        for stem in {row['category'] for row in self.entries}:
            txt = (ROOT / f'{stem}.txt').read_text().splitlines()
            md = (ROOT / f'{stem}.md').read_text()
            for row in self.entries:
                if row['category'] != stem:
                    continue
                index = row['line'] - 1
                self.assertTrue(txt[index].startswith(f"[{row['number']}]"), row)
                page = next(s for s in reversed(txt[:index]) if s.startswith('PDF page '))
                self.assertEqual(page, f"PDF page {row['page']}")
                self.assertIn(f'id="{row["anchor"]}"', md)
                self.assertNotIn(row['anchor'], seen)
                seen.add(row['anchor'])

    def test_coverage(self):
        self.assertEqual(len(OUTLINE), 386)
        numbers = {r['number'] for r in self.entries if r['kind'] != 'chart'}
        self.assertTrue(OUTLINE.keys() <= numbers)
        self.assertTrue({f'{n}.0' for n in range(1, 66)} <= numbers)
        pages = []
        for f in ROOT.glob('*.txt'):
            pages.extend(map(int, re.findall(r'^PDF page (\d+)$', f.read_text(), re.M)))
        self.assertEqual(sorted(pages), list(range(1, 91)))
        for n in range(1, 182):
            self.assertTrue(Path(f'data/ocr/{n:03}.txt').read_text().strip(), n)

    def test_initiative_example_and_printed_spelling(self):
        self.assertIn('Commonwealth total of ‘47', Path('data/ocr/013.txt').read_text())
        for suffix in ('txt', 'md'):
            copy = (ROOT / f'land.{suffix}').read_text()
            section = copy.split('[7.0] INITIATIVE', 1)[1].split('[8.0] LAND MOVEMENT', 1)[0]
            self.assertIn('of a given army', section)
            self.assertIn('who has “Initiative”', section)
            self.assertIn('keepts that Initiative', section)
            self.assertIn('two “turns” in a row', section)
            self.assertIn('Initiative Determinate Stage', section)
            self.assertIn('were to roll a ‘4’', section)
            self.assertIn('were to roll a ‘1’', section)
            self.assertIn('Commonwealth total of ‘4’ (3 + 1 = 4)', section)
            self.assertIn('Declaration Phase, whether', section)
            self.assertIn('usually predetermined. Check', section)
        phrase = 'Commonwealth total of ‘47 (3 + 1 = 4)'
        for page, number in ((13, '7.15'), (14, '7.14')):
            sample = f'{page}\n[{number}] {phrase}'
            self.assertEqual(list(blocks(page, sample))[-1][-1], [phrase])

    def test_continual_movement_preserves_printed_disagreements(self):
        raw = Path('data/ocr/014.txt').read_text()
        self.assertIn('CPA’s of fen or less', raw)
        self.assertIn('must expend fwo CP’s', raw)
        for suffix in ('txt', 'md'):
            copy = (ROOT / f'land.{suffix}').read_text()
            self.assertIn('CPA’s of ten or less', copy)
            self.assertIn('greater than 50% of their base CPA', copy)
            self.assertIn('‘8’ could not go higher than ‘12’, a ‘10’ no higher than ‘15’', copy)
            self.assertIn('Cases 6.26, 8.17, and 8.23.', copy)
            self.assertIn('CP’s for all actions it performs.', copy)
            self.assertIn('no combat occurs until all movement has ceased', copy)
            self.assertIn('regardless of the number of CP’s remaining', copy)
            self.assertIn('Reserve Status is an exception to 8.22.', copy)
            self.assertIn('must expend two CP’s to break “Contact” — or four CP’s', copy)
        for page, number in ((13, '8.17'), (14, '8.18')):
            phrase = 'CPA’s of fen or less'
            sample = f'{page}\n[{number}] {phrase}'
            self.assertEqual(list(blocks(page, sample))[-1][-1], [phrase])

    def test_motorized_road_fraction(self):
        raw = Path('data/ocr/014.txt').read_text()
        self.assertIn('The costs range from % CP', raw.split('\n')[129])
        for suffix in ('txt', 'md'):
            copy = (ROOT / f'land.{suffix}').read_text()
            self.assertIn('range from ½ CP for roads (for motorized units) to + 8', copy)
        phrase = 'The costs range from % CP for roads (for motorized units)'
        for page, number in ((14, '8.32'), (15, '8.31')):
            sample = f'{page}\n[{number}] {phrase}'
            self.assertEqual(list(blocks(page, sample))[-1][-1], [phrase])

    def test_wadi_rates_across_page_break(self):
        road = 'Road Breakdown Rate (% BP)'
        continuation = 'there is no additional Breakdown cost (i.e., it is still 4% BP).'
        self.assertIn(road, Path('data/ocr/014.txt').read_text())
        self.assertIn(continuation, ' '.join(Path('data/ocr/015.txt').read_text().split()))
        for suffix in ('txt', 'md'):
            copy = (ROOT / f'land.{suffix}').read_text()
            wadi = copy.split('[8.41]', 1)[1].split('[8.42]', 1)[0]
            before, after = wadi.split('PDF page 15')
            self.assertIn('Road Breakdown Rate (½ BP)', before)
            self.assertIn('rain-swollen wadi by Road is +2 CP’s', before)
            self.assertIn(continuation.replace('4%', '½'), after)
            self.assertIn('Abandoned (see 5.33)', copy)
            self.assertIn('no motorized unit or AFV', copy)
        for page, prefix, phrase in (
                (14, '[8.42] ', road), (15, '[8.41] ', road),
                (15, '[8.42] ', continuation), (14, '', continuation)):
            with self.subTest(page=page, prefix=prefix, phrase=phrase):
                sample = f'{page}\n{prefix}{phrase}'
                self.assertEqual(list(blocks(page, sample))[-1][-1], [phrase])

    def test_pipeline_addendum_has_only_a_markdown_alias(self):
        self.assertIn('[27.32] (clarification) This includes pipeline in',
                      Path('data/ocr/045.txt').read_text().split('\n')[202])
        matches = [(r['anchor'], r['page']) for r in self.entries
                   if r['number'] in {'27.32', '27.52'}]
        self.assertEqual(matches, [('rule-27-32', 38), ('rule-27-52', 39),
                                   ('addendum-27-52', 45)])
        land = (ROOT / 'land.txt').read_text().splitlines()
        self.assertEqual(land[5368], '[27.52] Addendum')
        self.assertIn('pipeline in railroad hexes', land[5370])
        md = (ROOT / 'land.md').read_text()
        self.assertEqual(md.count('id="addendum-27-32"'), 1)
        self.assertIn('<a id="addendum-27-52"></a><a id="addendum-27-32"></a>'
                      '\n\n**[27.52] Addendum**', md)

    def test_source_exceptions(self):
        land = (ROOT / 'land.txt').read_text()
        self.assertIn('01xx hexrow of a Map Section overlays the 39xx hexrow', land)
        self.assertIn('San Simeon to play it', land)
        self.assertEqual([r['page'] for r in self.entries if r['number'] == '12.0'], [19, 45])
        self.assertEqual([r['printed_number'] for r in self.entries if 'printed_number' in r],
                         ['42.7', '42.8', '42.81', '42.82'])
