"""Embed the private engagement export in a self-contained offline review."""
import json
from pathlib import Path

base = Path(__file__).resolve().parent
traces = json.loads((base / "engagement.json").read_text(encoding="utf-8"))
expected = {"once": 1, "repeat": 2}
if sorted(run["id"] for run in traces["runs"]) != sorted(expected):
    raise ValueError("Expected one run for each engagement branch")

for run in traces["runs"]:
    frames = run["frames"]
    if frames[0]["kind"] != "start" or (frames[-1]["kind"], frames[-1]["actor"]) != ("finish", "cw"):
        raise ValueError("Incomplete engagement")
    if sum(f["kind"] == "fire" for f in frames) != expected[run["id"]]:
        raise ValueError("Unexpected number of exchanges")
    for i, frame in enumerate(frames):
        for side in ("axis", "cw"):
            if frame[side]["hex"] not in {"B1219", "B1220", "B1221", "B1222", "B1223"}:
                raise ValueError("Position outside the Clear patch")
        if frame["kind"] == "fire":
            losses = [frames[i - 1][s]["toe"] - frame[s]["toe"] for s in ("axis", "cw")]
            if losses != frame["losses"] or len(frame["points"]) != 2 or len(frame["dice"]) != 2:
                raise ValueError("Expected fire by both sides and losses by receiving side")

template = (base / "engagement.template.html").read_text(encoding="utf-8")
if template.count("__TRACES__") != 1:
    raise ValueError("Expected a single template placeholder")
payload = json.dumps(traces, separators=(",", ":"), allow_nan=False).replace("<", r"\u003c")
(base / "engagement.html").write_text(template.replace("__TRACES__", payload), encoding="utf-8")
