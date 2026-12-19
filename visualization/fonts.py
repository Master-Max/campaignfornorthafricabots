"""Open-licensed type for offline SVG and HTML exports. See visualization/fonts.md."""
from base64 import b64encode
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / 'assets/fonts'
FAMILIES = {
    'sans': ('Arimo', (400, 700)),
    'serif': ('Tinos', (400, 700)),
    'display': ('Jost', (900,)),
}


@cache
def font_css(*roles):
    """Return CSS text, including each role's notice, license and Latin WOFF2 data."""
    result = []
    for role in dict.fromkeys(roles or FAMILIES):
        family, weights = FAMILIES[role]
        stem = family.lower().replace(' ', '-')
        license_text = (ROOT / f'{stem}-LICENSE.txt').read_text(encoding='utf-8')
        result.append(f'/* {license_text} */')
        for weight in weights:
            face = ROOT / f'{stem}-latin-{weight}-normal.woff2'
            data = b64encode(face.read_bytes()).decode('ascii')
            result.append(f"@font-face{{font-family:'{family}';font-style:normal;"
                          f"font-weight:{weight};src:url(data:font/woff2;base64,{data}) format('woff2')}}")
    return '\n'.join(result)
