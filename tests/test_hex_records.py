import json
from pathlib import Path
import subprocess
import sys
import unittest

from campaign.hex_records import ROOT, records


class HexRecordTests(unittest.TestCase):
    def test_equality(self):
        data = ROOT / 'data'
        atlas = json.loads((data/'map/atlas.json').read_text())
        parsed = [json.loads(line) for line in (data/'semantic/hexes.jsonl').read_text().splitlines()]
        self.assertEqual(parsed, list(records(atlas)))
        by_id = {record['id']: record for record in parsed}
        self.assertEqual(len(by_id), 7079)
        self.assertEqual(sum(len(h['aliases']) for h in parsed), 91)
        for tile in atlas['hexes']:
            row = by_id[tile['id']]
            self.assertEqual(row['neighbors'], tile['neighbors'])
            self.assertEqual(row['terrain'], tile['terrain'])
            self.assertEqual(row['review_status'], 'unreviewed')
            self.assertEqual(set(row), {'id', 'neighbors', 'aliases', 'name', 'features',
                                        'terrain', 'terrain_method', 'terrain_disagreement',
                                        'synthetic_id', 'pages', 'review_status'})
        self.assertEqual(by_id['B0101']['aliases'], ['A0134'])
        self.assertEqual(by_id['B5501']['terrain_disagreement']['A5534'], 'coast')
        self.assertEqual(by_id['M0106']['pages'], [188])

    def test_stdlib_only(self):
        # No site packages, checkout on sys.path or assets in the working directory.
        script = '''
from pathlib import Path
from runpy import run_path
import sys, json
records = run_path(sys.argv[1])['records']
with open(sys.argv[2]) as stream:
    expected = list(records(json.load(stream)))
with open(sys.argv[3]) as stream:
    assert expected == [json.loads(line) for line in stream]
'''
        subprocess.run([sys.executable, '-I', '-S', '-c', script, ROOT/'campaign/hex_records.py',
                        ROOT/'data/map/atlas.json', ROOT/'data/semantic/hexes.jsonl'],
                       cwd=Path(sys.executable).parent, check=True)
