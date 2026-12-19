"""Sparse pointy-top axial maps. See game/map.md for the JSON contract."""

from copy import deepcopy
import json
from pathlib import Path
import re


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


def render_svg(board, placements=(), symbols_svg="", *, terrain_colors=None, labels=True):
    """Load the optional SVG renderer only for explicit rendering requests."""
    from campaign.map_render import render_svg as draw

    return draw(board, placements, symbols_svg, terrain_colors=terrain_colors, labels=labels)
