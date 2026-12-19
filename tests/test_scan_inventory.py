"""S02 scan coverage and blind export invariants."""
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import tempfile
import unittest

import numpy as np
from PIL import Image
import pymupdf

from campaign import scan_inventory as scans


class ScanInventoryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.records = [json.loads(line) for line in scans.LEDGER.read_bytes().splitlines()]

    def test_rebuild_from_pdf(self):
        scans.check(scans.build())

    def test_exact_partition(self):
        self.assertEqual([row['page'] for row in self.records], list(range(1, 91)))
        ids = set()
        for row in self.records:
            with self.subTest(page=row['page']):
                self.assertEqual(row['id'], f'p{row["page"]:03}')
                self.assertEqual(row['size'], [2552, 3300])
                self.assertEqual(row['source_sha256'], scans.DIGEST)
                width, height = row['size']
                boxes = []
                area = 0
                for region in row['regions']:
                    self.assertTrue(region['id'].startswith(row['id'] + '-'))
                    self.assertNotIn(region['id'], ids)
                    ids.add(region['id'])
                    self.assertEqual(region['status'], 'unchecked')
                    x, y, u, v = region['box']
                    self.assertTrue(0 <= x < u <= width and 0 <= y < v <= height)
                    for a, b, c, d in boxes:
                        self.assertTrue(u <= a or c <= x or v <= b or d <= y)
                    area += (u - x) * (v - y)
                    boxes.append(region['box'])
                # Inside, pairwise disjoint, and the area of the entire native scan.
                self.assertEqual(area, width * height)
        self.assertEqual(len(ids), 440)

    def test_layouts(self):
        def names(n):
            return [r['id'].split('-')[1] for r in self.records[n-1]['regions']]

        self.assertEqual(names(12), ['header', 'c1', 'c2', 'c3', 'footer'])
        self.assertEqual(names(48), ['header', 'c1', 'c2', 'footer'])
        self.assertEqual(names(70), ['header', 'table', 'notes', 'footer'])
        self.assertEqual(names(71), ['header', 'upper1', 'upper2', 'lower1', 'lower2', 'footer'])
        self.assertGreater(self.records[6]['regions'][2]['across_right'], 0)

    def test_blind_pixels(self):
        # Raw embedded samples as an independent reference, including a rotated page.
        with tempfile.TemporaryDirectory() as tmp, pymupdf.open(scans.SOURCE) as doc:
            for target, box in [('p007', [850, 450, 2450, 1060]), ('p012-c2', None),
                                ('p014', [900, 1890, 1692, 2350]), ('p048-footer', None),
                                ('p070', None)]:
                directory = Path(tmp) / target
                scans.export(target, directory, box)
                manifest = json.loads((directory / 'manifest.json').read_text())
                n = int(target[1:4])
                page = doc[n-1]
                pix = pymupdf.Pixmap(doc, page.get_images()[0][0])
                data = np.frombuffer(pix.samples, dtype=np.uint8).reshape(3300, 2552)
                if page.rotation == 180:
                    data = data[::-1, ::-1]
                if '-' in target:
                    region = next(r for r in self.records[n-1]['regions'] if r['id'] == target)
                    x, y, u, v = region['box']
                    self.assertEqual(manifest['core_box'], region['box'])
                    self.assertEqual(manifest['core_sha256'], region['sha256'])
                    self.assertEqual(sha256(data[y:v, x:u].tobytes()).hexdigest(), region['sha256'])
                    box = [max(0, x-96), max(0, y-96), min(2552, u+96), min(3300, v+96)]
                self.assertEqual(manifest['box'], box or [0, 0, 2552, 3300])
                x, y, u, v = manifest['box']
                expected = data[y:v, x:u].tobytes()
                path = directory / 'scan.png'
                with Image.open(path) as image:
                    self.assertEqual(image.info, {})
                    self.assertEqual(image.size, (u-x, v-y))
                    self.assertEqual(image.tobytes(), expected)
                self.assertEqual(manifest['png_sha256'], sha256(path.read_bytes()).hexdigest())
                self.assertEqual(manifest['sha256'], sha256(expected).hexdigest())

    def test_reject_modified_inventory(self):
        with tempfile.TemporaryDirectory() as tmp:
            ledger = Path(tmp) / 'pages.jsonl'
            for field, value in [('box', [1, 0, 2552, 127]), ('status', 'reviewed'),
                                 ('sha256', '0' * 64), ('id', 'p012-c1')]:
                altered = deepcopy(self.records)
                altered[11]['regions'][0][field] = value
                ledger.write_bytes(scans.encode(altered))
                with self.assertRaisesRegex(ValueError, 'differs'):
                    scans.check(self.records, ledger)
                with self.assertRaisesRegex(ValueError, 'mismatch'):
                    scans.export('p012-c2', Path(tmp) / 'packet', ledger=ledger)

    def test_reject_bad_inputs(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / 'packet'
            with self.assertRaisesRegex(ValueError, 'supplied scan'):
                scans.export('p012', out, source=scans.LEDGER)
            for target, box in [('p091', None), ('p048-c3', None), ('p014', [-1, 1, 2, 3]),
                                ('p014', [1, 2, 1, 3]), ('p014-c1', [1, 1, 2, 3])]:
                with self.assertRaises(ValueError):
                    scans.export(target, out, box)
            self.assertFalse(out.exists())
            with self.assertRaises(FileExistsError):
                scans.export('p012', Path(tmp))
