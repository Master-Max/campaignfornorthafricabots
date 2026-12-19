"""Embed the two matched, referee-private Land turn exports for offline review."""
import json
from pathlib import Path

base = Path(__file__).resolve().parent
traces = json.loads((base / "turn.json").read_text(encoding="utf-8"))
opening = json.loads((base / "engagement.json").read_text(encoding="utf-8"))
if sorted(r["id"] for r in traces["runs"]) != ["once", "repeat"]:
    raise ValueError("Expected both barrage branches")

# The shared narrative uses these two specific practice policies. Refuse
# to silently attach it to a new order, different route or later recovery.
for run in traces["runs"]:
    branch, frames, tail = run["id"], run["frames"], run["continuation"]
    if {"id": branch, "frames": frames} not in opening["runs"]:
        raise ValueError("Opening events disagree with engagement.json")
    once = branch == "once"
    if len(frames) != (10 if once else 16) or len(tail) != 6:
        raise ValueError("Unexpected branch length")
    if [i for i, f in enumerate(frames) if f["kind"] == "fire"] != ([6] if once else [6, 12]):
        raise ValueError("Unexpected barrage sequence")
    expected = [
        ("axis", "first" if once else "second", None),
        ("axis", "hold", None) if once else ("cw", "move", "B1223"),
        ("cw", "move", "B1223") if once else ("axis", "hold", None),
        ("axis", "first", None),
        ("axis", "move", "B1221" if once else "B1219"),
        ("cw", "hold", None),
    ]
    previous = frames[-1]
    for i, f in enumerate(tail):
        if (f["actor"], f["kind"], f["target"]) != expected[i]:
            raise ValueError("Unexpected follow-up decision")
        if (f["stage"], f["reset"], f["turnEnd"]) != ("IV" if i < 3 else "V", i == 2, i == 5):
            raise ValueError("Unexpected stage boundary")
        if f["cost"] != (2 if f["kind"] == "move" else 0) or f["revision"] <= previous["revision"]:
            raise ValueError("Unexpected cost or revision")
        if f["recovery"] != ([2, 0] if not once and i == 2 else [0, 0]):
            raise ValueError("Unexpected time or amount of recovery")
        for j, side in enumerate(("axis", "cw")):
            before, after = previous[side], f[side]
            moved = f["actor"] == side and f["kind"] == "move"
            spent = before["spent"] + (f["cost"] if moved else 0)
            if f["stageSpent"][j] != spent or after != {
                **before,
                "hex": f["target"] if moved else before["hex"],
                "fuel": before["fuel"] - int(moved),
                "cohesion": before["cohesion"] + f["recovery"][j],
                "spent": 0 if f["reset"] else spent,
            }:
                raise ValueError("Inconsistent post-order ledger")
        previous = f

template = (base / "turn.template.html").read_text(encoding="utf-8")
if template.count("__TRACES__") != 1:
    raise ValueError("Expected a single template placeholder")
payload = json.dumps(traces, separators=(",", ":"), allow_nan=False).replace("<", r"\u003c")
(base / "turn.html").write_text(template.replace("__TRACES__", payload), encoding="utf-8")
