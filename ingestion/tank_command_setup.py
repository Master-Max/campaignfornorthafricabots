"""Export just the assessed p. 149 Libyan Tank Command to the GT1 host."""
import json

from campaign import chart_readings
from campaign.campaign_setup import FIXTURES, ROOT, table

TARGET = FIXTURES / "tank-command.tsv"
CASE = "4.44b Libyan Tank Command"


def build():
    # Qualified lookup verifies assessment and both reader digests. Never
    # regenerate from OCR or silently select one reader's raw chart.
    panel = chart_readings.load(case=CASE, verify_source=False)[1][CASE]
    # The setup manifest carries the HQs but not the printed exceptions.
    # If either changes, revisit the Rust branches before rebuilding.
    opening = (ROOT / "data/rules/scenarios.txt").read_text().split("[60.31]")[1].split("[60.32]")[0]
    if ("C3919: Aresca Regt (T; LTC, Det: all except XX)" not in opening
            or "Bardia (C4321): Trivoli Regt (T; LTC; Det: II(M) and IX(L))" not in opening):
        raise ValueError("recheck Libyan Tank Command detachments under §60.31")
    catalog = (ROOT / "data/semantic/counters.jsonl").read_text().splitlines()
    candidates = {}
    for piece in map(json.loads, catalog):
        if (piece["side"] == "Axis" and piece["faction"] == "Italian"
                and piece["kind"] == "Ground unit" and piece["back"] is None):
            candidates.setdefault(piece["front"]["label"], []).append(piece["id"])

    rows = [["row", "abbreviation", "assigned_to", "note", "code", "toe", "weapon", "candidate"]]
    parents = []
    for i, (note, unit, label, code, equipment, arrives) in enumerate(panel["rows"], 1):
        depth, remainder = divmod(len(unit) - len(unit.lstrip(" ")), 2)
        if remainder or depth > len(parents) or arrives != "D":
            raise ValueError(f"recheck hierarchy or arrival at row {i}")
        parents[depth:] = [label]
        (candidate,) = candidates[label]
        points, weapon = equipment.split(" × ")
        rows.append([str(i), label, parents[depth - 1] if depth else "-", note or "-",
                     code, points, weapon, candidate])
    return table(rows)


if __name__ == "__main__":
    TARGET.write_text(build())
