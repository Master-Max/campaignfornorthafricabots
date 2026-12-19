from base64 import b64decode
import hashlib
import json
import re
import unittest
import xml.etree.ElementTree as ET

from campaign.fonts import FAMILIES, ROOT, font_css


class FontTests(unittest.TestCase):
    def test_offline_sources(self):
        manifest = json.loads((ROOT / 'sources.json').read_text())
        for role, (family, weights) in FAMILIES.items():
            name = family.lower().replace(' ', '-')
            meta = manifest[name]
            self.assertEqual(meta['license'], 'OFL-1.1')
            style = ET.Element('style')
            style.text = font_css(role, role)
            css = ET.fromstring(ET.tostring(style)).text
            self.assertIn((ROOT / f'{name}-LICENSE.txt').read_text(), css)
            fonts = re.findall(r'url\(data:font/woff2;base64,([^)]*)\)', css)
            for weight, encoded in zip(weights, fonts, strict=True):
                blob = b64decode(encoded, validate=True)
                self.assertEqual(blob[:4], b'wOF2')
                expected = meta['files'][f'{name}-latin-{weight}-normal.woff2']
                self.assertEqual(hashlib.sha256(blob).hexdigest(), expected)
