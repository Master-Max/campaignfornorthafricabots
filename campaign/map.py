"""Sparse pointy-top axial maps. See docs/map.md for the JSON contract."""

from collections import defaultdict
from copy import deepcopy
from html import escape
import json
from math import ceil, sqrt
from pathlib import Path
import re
from xml.etree import ElementTree as ET


DIRECTIONS = {
    "E": (1, 0), "SE": (0, 1), "SW": (-1, 1),
    "W": (-1, 0), "NW": (0, -1), "NE": (1, -1),
}
_OPPOSITE = dict(zip(DIRECTIONS, ("W", "NW", "NE", "E", "SE", "SW")))
_BAD_XML = re.compile(r"[^\x09\x0a\x0d\x20-\ud7ff\ue000-\ufffd\U00010000-\U0010ffff]")


def _text(value):
    return isinstance(value, str) and bool(value.strip()) and not _BAD_XML.search(value)


def _strings(value):
    return isinstance(value, list) and all(map(_text, value))


def validate_map(data):
    """Return all schema and topology errors. Missing data is allowed."""
    if not isinstance(data, dict) or not isinstance(data.get("hexes"), list):
        return ["hexes must be an array"]
    errors = []
    ids = set()
    positions = {}
    sides = {}
    for index, tile in enumerate(data["hexes"]):
        label = f"hexes[{index}]"
        if not isinstance(tile, dict):
            errors.append(f"{label} must be an object")
            continue
        key = tile.get("id")
        if not _text(key):
            errors.append(f"{label}.id must be a nonblank string")
        elif key in ids:
            errors.append(f"{label} duplicate id {key!r}")
        else:
            ids.add(key)
        q, r = tile.get("q"), tile.get("r")
        valid = type(q) is int and type(r) is int
        if not valid:
            errors.append(f"{label} requires integer q and r")
        elif (q, r) in positions:
            errors.append(f"{label} duplicate coordinates {(q, r)}")
        else:
            positions[q, r] = key
        for field in ("terrain", "name"):
            if tile.get(field) is not None and not _text(tile[field]):
                errors.append(f"{label}.{field} must be text or null")
        if not _strings(tile.get("sources", [])):
            errors.append(f"{label}.sources must be an array of references")
        edges = tile.get("edges", {})
        if not isinstance(edges, dict):
            errors.append(f"{label}.edges must be an object")
            continue
        for direction, features in edges.items():
            side = f"{label}.edges.{direction}"
            if direction not in DIRECTIONS:
                errors.append(f"{side} unknown direction")
            elif features is None:
                continue
            elif not _strings(features) or len(features) != len(set(features)):
                errors.append(f"{side} requires distinct feature strings or null")
            elif valid:
                dq, dr = DIRECTIONS[direction]
                reverse = (q + dq, r + dr, _OPPOSITE[direction])
                if reverse in sides and sides[reverse] != set(features):
                    errors.append(f"{side} conflicts with opposite edge")
                sides[q, r, direction] = set(features)
    return errors


class HexMap:
    """Indexed snapshot. Treat tiles as read-only to keep the index valid."""

    def __init__(self, data):
        errors = validate_map(data)
        if errors:
            raise ValueError("\n".join(errors))
        self.tiles = {t["id"]: deepcopy(t) for t in data["hexes"]}
        self._index = {(t["q"], t["r"]): k for k, t in self.tiles.items()}

        self.aliases = {}
        for key, tile in self.tiles.items():
            for scan in tile.get("scans", []):
                alias = scan["id"]
                if alias in self.tiles and alias != key or self.aliases.get(alias, key) != key:
                    raise ValueError(f"conflicting scan alias {alias!r}")
                self.aliases[alias] = key

    def resolve(self, key):
        """Resolve an overlapping printed address to the canonical map key."""
        return self.aliases.get(key, key)

    @classmethod
    def from_dict(cls, data):
        return cls(data)

    def neighbor(self, key, direction):
        tile = self.tiles[self.resolve(key)]
        dq, dr = DIRECTIONS[direction]
        return self._index.get((tile["q"] + dq, tile["r"] + dr))

    def neighbors(self, key):
        return {d: other for d in DIRECTIONS if (other := self.neighbor(key, d)) is not None}

    def edge(self, key, direction):
        key = self.resolve(key)
        other = self.neighbor(key, direction)
        features = self.tiles[key].get("edges", {}).get(direction)
        if features is None and other is not None:
            features = self.tiles[other].get("edges", {}).get(_OPPOSITE[direction])
        return features


def load_map(path):
    return HexMap(json.loads(Path(path).read_text(encoding="utf-8")))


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
