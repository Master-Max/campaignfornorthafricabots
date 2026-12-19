"""Rebuild the provisional §64.3 opening slice with python -m campaign.export_roster."""

import json
from pathlib import Path

from campaign import september_formations

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "engine/fixtures/roster.tsv"
HEADER = "front_candidate side nationality label arrives hex parent regiment attached_to toe source".split()


def front(counters, label, side, faction):
    """Require a unique, single supplied front. No face overrides or alternate backs."""
    matches = [piece for piece in counters if piece["front"]["label"] == label]
    if len(matches) != 1:
        raise ValueError(f"missing or ambiguous label {label}")
    piece = matches[0]
    if (piece["side"] != side or piece["faction"] != faction
            or piece["kind"] != "Ground unit" or piece["back"] is not None
            or "face_evidence" in piece or piece["confidence"]["side"] != "high"):
        raise ValueError(f"unsupported face {piece['id']}")
    return piece["id"]


def records(counters, formations, scenarios):
    # §60.31 and September note a. The two tank rows' own TOE cells are
    # blank. Keep p149's separate OA reading and Aresca association explicit.
    axis = scenarios.split("[60.31]")[1].split("[60.32]")[0]
    for division, tank_key, deployment in (
        ("62", "sep1979-62-14", "C3918: 62 Marmarcia Div (I; Att: LXII(L) [T; Ar/LTC]"),
        ("63", "sep1979-63-15", "C4120: 63 Cirene Div (I; Att: LXIII (L) [T; Ar/LTC]"),
        ("61", None, None),
    ):
        rows = formations[division]["rows"]
        hq_key = f"sep1979-{division}-01"
        hq = rows[hq_key]
        location = deployment.split(":")[0] if deployment else "-"
        hq_id = front(counters, hq["abbreviation"], "Axis", "Italian")
        if (hq["candidate_ids"] != [hq_id] or hq["arrives"] != ("D" if deployment else "3/10")
                or (deployment and deployment not in axis)):
            raise ValueError(f"check HQ deployment {hq_key}")
        yield (hq_id, "Axis", "Italian", hq["abbreviation"], hq["arrives"], location,
               "-", "-", "-", hq["toe"], hq_key)
        if tank_key:
            tank = rows[tank_key]
            tank_id = front(counters, tank["abbreviation"], "Axis", "Italian")
            if (tank["candidate_ids"] != [tank_id] or tank["initial_attachment"] != division
                    or tank["local_deployment"]["hex"] != location or tank["arrives"] != "D"
                    or tank["toe"] or tank["note"] != "a"):
                raise ValueError(f"check tank deployment {tank_key}")
            oa = tank["local_oa"]
            yield (tank_id, "Axis", "Italian", tank["abbreviation"], tank["arrives"], location,
                   tank["parent"], oa["regiment"], hq_id, oa["toe"], tank_key + "+p149")

    # §60.41 explicitly detaches these from 7th Armored. Selected p117 OA
    # readings only. Omit the unclear Hussars understrength notation.
    allied = scenarios.split("[60.41]")[1].split("[60.42]")[0]
    if "D3612: 7th Armored Division (Det: all 7 Arm Div. units listed above)" not in allied:
        raise ValueError("check 7th Armored detachment")
    for label, location, printed, parent, toe in (
        ("1 RTR", "C3520", "1st RTR (7/7)", "7/7", "7 x A9"),
        ("1 KRRC", "C3922", "1st Kings Royal Rifle Corps (I; 7Spt/7)", "7Spt/7", "N"),
        ("3 RHA", "C3721", "3rd RHA (AT; 7Spt/7)", "7Spt/7", "6 x 2-pounders"),
        ("4 RHA", "C3922", "4th RHA (7 Spt/7)", "7Spt/7", "6 x 18/25-pounders"),
        ("11 Hus", "C3020", "11th Hus (R; 7Spt/7)", "7Spt/7", "-"),
    ):
        if not any(line.startswith(location + ":") and printed in line for line in allied.splitlines()):
            raise ValueError(f"check §60.41 {label}")
        yield (front(counters, label, "Allies", "British"), "Commonwealth", "British",
               label, "D", location, parent, "-", "-", toe, "60.41+p117")


def build():
    with (ROOT / september_formations.COUNTERS).open() as stream:
        counters = list(map(json.loads, stream))
    if len({c["id"] for c in counters}) != len(counters):
        raise ValueError("duplicate physical counter")
    base = ROOT / september_formations.BASE
    checked = september_formations.validate(base, ROOT / september_formations.COUNTERS)
    scenarios = (ROOT / "data/rules/scenarios.txt").read_text()
    rows = list(records(counters, checked["formations"], scenarios))
    if len({r[0] for r in rows}) != len(rows):
        raise ValueError("duplicate opening candidate")
    return "".join("\t".join(row) + "\n" for row in [HEADER, *rows])


if __name__ == "__main__":
    FIXTURE.write_text(build())
