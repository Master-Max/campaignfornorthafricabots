"""Render a source-review map as SVG."""

from collections import defaultdict
from html import escape
from math import ceil, sqrt
import re
from xml.etree import ElementTree as ET

from campaign.map import DIRECTIONS, _OPPOSITE, _text


# Radius 32. Clockwise vertices starting at the upper end of the east side.
_W = sqrt(3) * 16
_VERTICES = ((_W, -16), (_W, 16), (0, 32), (-_W, 16), (-_W, -16), (0, -32))


def _symbols(markup):
    wrapper = ET.fromstring(
        '<defs xmlns:xlink="http://www.w3.org/1999/xlink">' + markup + '</defs>'
    )
    ids, symbols = set(), set()
    for node in wrapper.iter():
        key = node.get("id")
        if key is None:
            continue
        if key in ids or key.startswith("map-"):
            raise ValueError(f"duplicate or reserved SVG id {key!r}")
        ids.add(key)
        if node.tag.split("}")[-1] == "symbol":
            symbols.add(key)
    return symbols


def render_svg(board, placements=(), symbols_svg="", *, terrain_colors=None, labels=True):
    """Render an SVG string. Supply trusted symbol fragments and optional hex colors."""
    symbols = _symbols(symbols_svg)
    stacks = defaultdict(list)
    for placement in placements:
        if not isinstance(placement, dict):
            raise ValueError("expected a placement object")
        key, symbol = placement.get("hex_id"), placement.get("symbol_id")
        if _text(key):
            key = board.resolve(key)
        if not _text(key) or key not in board.tiles:
            raise ValueError(f"unknown hex_id {key!r}")
        if not _text(symbol) or symbol not in symbols or any(c.isspace() for c in symbol):
            raise ValueError(f"invalid or missing symbol_id {symbol!r}")
        stacks[key].append(symbol)
    colors = terrain_colors or {}
    if any(not re.fullmatch(r"#[0-9a-fA-F]{6}", c) for c in colors.values()):
        raise ValueError("expected #RRGGBB terrain colors")
    centers = {k: (_W * (2*t["q"] + t["r"]), 48*t["r"]) for k, t in board.tiles.items()}
    xs, ys = zip(*centers.values()) if centers else ((0,), (0,))
    left, top = min(xs)-30, min(ys)-34
    width, height = max(xs)-left+30, max(ys)-top+34
    points = " ".join(f"{x:.4f},{y}" for x, y in _VERTICES)
    out = [
        '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
        f'viewBox="{left:.4f} {top} {width:.4f} {height}" font-family="sans-serif" '
        'text-anchor="middle" font-size="8">',
        f'<defs><polygon id="map-cell" points="{points}" stroke="#78858b" stroke-width=".6"/>'
        f'{symbols_svg}</defs>',
    ]
    edges, units = [], []
    for key, (x, y) in centers.items():
        tile = board.tiles[key]
        terrain, name = tile.get("terrain"), tile.get("name")
        fill = colors.get(terrain, "#f3edda") if terrain else "#e1e5e8"
        transform = f'translate({x:.4f} {y})'
        title = " · ".join(filter(None, [key, name, terrain or "?", *tile.get("sources", [])]))
        out.append(f'<g id="map-hex-{key.encode().hex()}" data-hex-id="{escape(key)}" '
                   f'transform="{transform}"><title>{escape(title)}</title>'
                   f'<use href="#map-cell" fill="{fill}"/>')
        if labels:
            for value, offset in ((key, -13), (name, 4), (terrain or "?", 17)):
                if value:
                    fit = ' textLength="39" lengthAdjust="spacingAndGlyphs"' if len(value) > 7 else ""
                    out.append(f'<text y="{offset}"{fit}>{escape(value)}</text>')
        out.append('</g>')
        for i, d in enumerate(DIRECTIONS):
            features = tile.get("edges", {}).get(d)
            if not features:
                continue
            other = board.neighbor(key, d)
            if other is not None and other < key and board.tiles[other].get("edges", {}).get(_OPPOSITE[d]):
                continue
            a, b = _VERTICES[i], _VERTICES[(i+1) % 6]
            edges.append(f'<path transform="{transform}" d="M{a[0]:.4f},{a[1]}L{b[0]:.4f},{b[1]}">'
                         f'<title>{escape(", ".join(features))}</title></path>')
        if key in stacks:
            stack = stacks[key]
            cols = ceil(sqrt(len(stack)))
            rows = ceil(len(stack)/cols)
            size = 40/cols
            for i, symbol in enumerate(stack):
                ux, uy = x + (i % cols - cols/2)*size, y + (i//cols - rows/2)*size
                units.append(f'<use href="#{escape(symbol)}" data-hex-id="{escape(key)}" '
                             f'x="{ux:.4f}" y="{uy:.4f}" width="{size:.4f}" height="{size:.4f}"/>')
    out.append('<g stroke="#864427" stroke-width="2">')
    out.extend(edges)
    out.append('</g>')
    out.extend(units)
    out.append('</svg>')
    return "".join(out)
