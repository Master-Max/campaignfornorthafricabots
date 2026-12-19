"""Rebuild the offline host replay with python3 review/build_land.py."""
import json
from pathlib import Path

base = Path(__file__).resolve().parent
traces = json.loads((base / "land-traces.json").read_text())
assert [run["id"] for run in traces["runs"]] == ["quiet", "hold", "withdraw"]
for run in traces["runs"]:
    previous = run["initial"]
    for event in run["events"]:
        if event["path"]:
            side = event["actor"]
            assert event["path"][0] == previous[side]["tank"]
            assert event["path"][-1] == event[side]["tank"]
        previous = event

template = (base / "land.template.html").read_text()
assert template.count("__TRACES__") == 1
payload = json.dumps(traces, separators=(",", ":"), allow_nan=False).replace("<", r"\u003c")
(base / "land.html").write_text(template.replace("__TRACES__", payload))
