import json
from pathlib import Path
import tempfile
import unittest

from campaign.ocr import cached, page_hash, read_cache, run, save_cache
from campaign.verify import check_chunks, read, verify


class ArchiveTests(unittest.TestCase):
    def test_inventory(self):
        self.assertIn('385 map tiles', verify())

    def test_reject_gap_or_overlap(self):
        for change in (1, -1):
            data = read('data/chunks.json')
            data['chunks'][0]['last'] += change
            with self.assertRaisesRegex(ValueError, 'gap or overlap'):
                check_chunks(data, 192)

    def test_ocr_cache(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            path = root / '001.txt'
            path.write_text('raw')
            self.assertFalse(cached(root, read_cache(root), 1))
            save_cache(root, {path.name: page_hash(path)})
            self.assertTrue(cached(root, read_cache(root), 1))
            with self.assertRaisesRegex(ValueError, 'supplied scan'):
                run(path, root, [1], 1)
            path.write_text('changed')
            self.assertFalse(cached(root, read_cache(root), 1))
            meta = root / 'index.json'
            meta.write_text(json.dumps({'source_sha256': 'wrong', 'schema': 1, 'pages': {}}))
            with self.assertRaisesRegex(ValueError, 'Incompatible'):
                read_cache(root)
