import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from campaign import map_benchmark as bench


class BenchmarkTests(unittest.TestCase):
    def test_manifest(self):
        self.assertEqual(bench.sample(), bench.read(bench.BASE/'manifest.json'))
        self.assertEqual(bench.schema(), bench.read(bench.BASE/'schema.json'))

    def test_export(self):
        with tempfile.TemporaryDirectory() as tmp, patch('campaign.map_review.Index', side_effect=AssertionError), \
                patch.object(bench,'geometry',side_effect=AssertionError):
            bench.main(['export','p04',tmp])
            self.assertEqual({p.name for p in Path(tmp).iterdir()},
                             {'source.png','labeled.png','template.json','key.png'})
            self.assertEqual(bench.read(Path(tmp)/'template.json'),bench.template('p04'))

    def test_cli(self):
        with tempfile.TemporaryDirectory() as tmp:
            a,b,p = [Path(tmp)/k for k in 'abp']
            data = bench.template('p04')
            for group in ('cells','sides'):
                for layers in data[group].values():
                    for k in layers:
                        layers[k] = 'absent'
            data['reader'] = 'first'
            data['cells']['B0901']['point'] = 'unknown'
            data['sides']['B0901/B0902']['route'] = ['road','railroad']
            bench.dump(a,data)
            bench.main(['validate',str(a)])
            with self.assertRaises(ValueError):
                bench.score(a,a)
            data['reader'] = 'second'
            data['cells']['B0902']['fill'] = ['clear']
            bench.dump(b,data)
            p.write_text('{"hex":"B0902","to":"A0934","kind":"road"}\n'
                         '{"hex":"B0901","to":"B0902","kind":"track"}\n')
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                bench.main(['score',str(a),str(b),'--predictions',str(p)])
            report = json.loads(out.getvalue())
            self.assertEqual(report['counts'],dict(agreement=46,unknown=1,disagreement=1,abstained=45))
            self.assertEqual(report['by_kind']['road']['tp'],1)
            self.assertEqual(report['by_kind']['railroad']['fn'],1)
            self.assertEqual(report['by_kind']['track']['fp'],1)
            data['cells']['A0934'] = data['cells'].pop('B0901')
            with self.assertRaises(ValueError):
                bench.validate(data)
            bench.dump(b,bench.template('p01'))
            with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
                bench.main(['validate',str(b)])
