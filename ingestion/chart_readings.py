"""Compare frozen rectangular chart readings without choosing a winning value."""
import argparse
import hashlib
import json
from pathlib import Path

import pymupdf

from .split import DIGEST, check_source

ROOT = Path(__file__).resolve().parents[1]
FIELDS = {"title", "groups", "columns", "rows", "notes", "uncertainties"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate key {key}")
        result[key] = value
    return result


def strings(values):
    return isinstance(values, list) and all(isinstance(v, str) for v in values)


def pair(values):
    return (isinstance(values, list) and len(values) == 2
            and all(type(v) is int and v > 0 for v in values))


def fields(chart, spec):
    """Yield stable, one-based addresses. Empty cell strings are literal blanks."""
    require(isinstance(chart, dict) and chart.keys() == FIELDS, "invalid chart fields")
    require(pair(spec["shape"]), "invalid shape")
    height, width = spec["shape"]
    require(isinstance(chart["title"], str) and chart["title"].strip(), "missing title")
    yield "title", chart["title"]
    for name in ("groups", "columns", "notes", "uncertainties"):
        require(strings(chart[name]) and all(s.strip() for s in chart[name]), f"invalid {name}")
        for index, value in enumerate(chart[name], 1):
            yield f"{name}/{index}", value
    require(len(chart["columns"]) == width, "column count")
    spans = spec["group_spans"]
    require(isinstance(spans, list) and len(spans) == len(chart["groups"]), "group count")
    end = 0
    for span in spans:
        require(pair(span) and end < span[0] <= span[1] <= width, "invalid group span")
        end = span[1]
    rows = chart["rows"]
    require(isinstance(rows, list) and len(rows) == height, "row count")
    for i, row in enumerate(rows, 1):
        require(strings(row) and len(row) == width, f"invalid row {i}")
        for j, value in enumerate(row, 1):
            yield f"rows/{i}/{j}", value


def compare(specs, a, b):
    """Retain both strings for every differing address, including missing notes."""
    require(all(isinstance(c, dict) and c.keys() == specs.keys() for c in (a, b)),
            "chart identifiers differ from packet")
    differences = []
    for case, spec in specs.items():
        left, right = (dict(fields(c[case], spec)) for c in (a, b))
        for key in left | right:
            if left.get(key) != right.get(key):
                differences.append({"chart": case, "field": key,
                                    "a": left.get(key), "b": right.get(key)})
    return differences


def check_notes(chart, spec):
    markers = spec["markers"]
    require(isinstance(markers, dict) and len(markers) == len(chart["notes"]), "note count")
    for marker, note in zip(markers, chart["notes"]):
        require(marker and note.startswith(marker), "note marker")
        locations = [[i, j] for i, row in enumerate(chart["rows"], 1)
                     for j, value in enumerate(row, 1) if marker in value]
        require(locations and all(pair(p) for p in markers[marker])
                and locations == markers[marker], f"marker locations for {marker}")


def load(page=97, root=ROOT):
    folder = root / "data/chart-readings" / f"p{page:03d}"
    meta = json.loads((folder / "assessment.json").read_bytes(), object_pairs_hook=unique)
    require(type(meta["page"]) is int and meta["page"] == page and page > 0, "wrong page")
    require(meta["readers"].keys() == {"a", "b"}, "expected readers a and b")
    require(meta["charts"] and meta["disposition"].strip(), "empty assessment")
    pdf = root / "source/CampaignNorthAfrica.pdf"
    check_source(pdf)
    with pymupdf.open(pdf) as doc:
        source = doc[page - 1]
        clip = pymupdf.Rect(meta["clip"])
        require(not clip.is_empty and source.rect.contains(clip), "invalid crop")
        pixels = source.get_pixmap(matrix=pymupdf.Matrix(3, 3), clip=clip).samples
    crop = hashlib.sha256(pixels).hexdigest()
    require(crop == meta["crop_sha256"], "crop digest mismatch")
    charts = {}
    changed = []
    for reader in ("a", "b"):
        raw = (folder / f"{reader}.json").read_bytes()
        if hashlib.sha256(raw).hexdigest() != meta["readers"][reader]:
            changed.append(reader)
        entry = json.loads(raw, object_pairs_hook=unique)
        charts[reader] = entry.pop("charts")
        require(type(entry["page"]) is int and entry == {
            "reader": reader, "page": page, "source_sha256": DIGEST, "crop_sha256": crop
        }, f"wrong identity or source for {reader}")
    differences = compare(meta["charts"], **charts)
    if differences or changed:
        raise ValueError(f"changed reader digests {changed}, disagreements "
                         + json.dumps(differences, ensure_ascii=False))
    for case, spec in meta["charts"].items():
        chart = charts["a"][case]
        require(strings(spec["cases"]) and case in spec["cases"]
                and spec["unit"].strip() and spec["finding"].strip(), "missing chart context")
        require(not chart["uncertainties"], f"{case} unresolved: {chart['uncertainties']}")
        check_notes(chart, spec)
    return meta, charts["a"]


def report(meta, charts, case=None, row=None, column=None):
    result = {"page": meta["page"], "disposition": meta["disposition"]}
    if case is None:
        require(row is None and column is None, "specify a chart")
        return dict(result, charts=len(charts), rows=sum(len(c["rows"]) for c in charts.values()),
                    cells=sum(len(r) for c in charts.values() for r in c["rows"]),
                    notes=sum(len(c["notes"]) for c in charts.values()), disagreements=0)
    require(case in charts, "unknown chart")
    chart = charts[case]
    result.update(chart, case=case, **meta["charts"][case])
    result["source"] = {"pdf": "source/CampaignNorthAfrica.pdf", "sha256": DIGEST,
                        "clip": meta["clip"], "crop_sha256": meta["crop_sha256"]}
    result["readers"] = meta["readers"]
    if row is not None:
        require(1 <= row <= len(chart["rows"]), "row out of range")
        result["row"] = row
        result["values"] = result.pop("rows")[row - 1]
    if column is not None:
        require(row is not None and 1 <= column <= len(chart["columns"]), "invalid row/column")
        result.update(column=column, heading=chart["columns"][column - 1],
                      value=result["values"][column - 1])
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--page", type=int, default=97)
    parser.add_argument("case", nargs="?")
    parser.add_argument("row", nargs="?", type=int)
    parser.add_argument("column", nargs="?", type=int)
    args = parser.parse_args()
    try:
        out = report(*load(args.page), args.case, args.row, args.column)
    except (ValueError, KeyError, TypeError, AttributeError, IndexError, OSError) as exc:
        parser.error(str(exc))
    print(json.dumps(out, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
