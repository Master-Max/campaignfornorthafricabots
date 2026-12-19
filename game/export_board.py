"""Rebuild the headless geometry fixture with python -m campaign.export_board."""

from hashlib import sha256
import json
from pathlib import Path
import re

from campaign.hex_records import records
from campaign.map import HexMap

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "engine/fixtures/board.tsv"


def project(atlas, semantic, pairs, joins):
    """Keep axial centers once. Check every stored side before dropping the links."""
    board = HexMap(atlas)
    labels = {}
    for pair in pairs:
        west, east = pair["west"], pair["east"]
        key = west["atlas_id"], east["atlas_id"]
        visible = sum(side["status"] == "visible" for side in (west, east))
        support = ("neither_complete", "one_complete", "both_complete")[visible]
        if (key in labels or support != pair["support"]
                or west["atlas_conflicts"] or east["atlas_conflicts"]):
            raise ValueError(f"conflicting seam review for {key}")
        labels[key] = support

    crossings = set()
    for expected, cell in zip(records(atlas), semantic, strict=True):
        key = cell["id"]
        if cell != expected or cell["review_status"] != "unreviewed":
            raise ValueError(f"stale or changed semantic record for {key}")
        if (not re.fullmatch(r"[ABCDEM][0-9]{4}", key)
                or cell["synthetic_id"] != key.startswith("M")):
            raise ValueError(f"invalid grid address {key}")
        if board.neighbors(key) != cell["neighbors"]:
            raise ValueError(f"stored links differ from axial neighbors for {key}")
        for direction, other in cell["neighbors"].items():
            if key.startswith("M") != other.startswith("M"):
                raise ValueError(f"Malta link to mainland at {key}")
            if key[0] < other[0]:
                crossings.add(f"{key} {direction} {other}")

        alias = support = "-"
        if cell["aliases"]:
            alias, = cell["aliases"]
            support = labels.pop((alias, key), None)
            if not support or not re.fullmatch(r"[ABCD][0-9]{4}", alias):
                raise ValueError(f"unmatched seam alias for {key}")
        # Only preserve water/coast indications. No implied land or passability.
        fill = cell["terrain"] if cell["terrain"] in ("coast", "sea") else "other"
        if cell["terrain_disagreement"]:
            fill = "disputed"
        tile = board.tiles[key]
        yield f"{key}\t{tile['q']}\t{tile['r']}\t{fill}\t{alias}\t{support}\n"

    if labels or crossings != {edge for join in joins.values() for edge in join["crossings"]}:
        raise ValueError("seam review or audited crossings differ from atlas")


def render(root=ROOT):
    maps = root / "data/map"
    audit = json.loads((maps / "seam-topology.json").read_bytes())
    for name, digest in audit["inputs"].items():
        if sha256((maps / name).read_bytes()).hexdigest() != digest:
            raise ValueError(f"stale seam audit for {name}")
    atlas = json.loads((maps / "atlas.json").read_bytes())
    pairs = json.loads((maps / "seam-review.json").read_bytes())["comparison"]["pairs"]
    with (root / "data/semantic/hexes.jsonl").open(encoding="utf8") as source:
        rows = project(atlas, map(json.loads, source), pairs, audit["joins"])
        return "id\tq\tr\tunverified_fill\talias\tlabel_support\n" + "".join(rows)


if __name__ == "__main__":
    FIXTURE.write_text(render(), encoding="utf8")
