"""Look up the September print comparison or check its offline evidence bindings."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import re

BASE = Path(__file__).resolve().parents[1] / "data/external"
CROSSWALK = BASE / "sep1979-crosswalk.json"
INDEX = BASE / "september-1979.json"
SCAN_SHA = "293537c9442d5b76d50f03c7b33ffd0f00bd624e6ac84d1307cb26f76d9ff60e"
RETYPING_SHA = "5db539e1fac4aea3ef152370fb732f1938307fe4b2d47ad93eb605db0a09f0fb"
INDEX_SHA = "d8383dbbfb698f0c17fbf6dc92e3b320a5bcec773f6e5e36d1e8517105c70b11"
# Last item starting in each printed column, in reading order.
ENDS = {(1, 1): 13, (1, 2): 30, (1, 3): 47, (2, 1): 67, (2, 2): 88,
        (2, 3): 106, (4, 1): 109, (4, 2): 113, (4, 3): 119}


def check(data, raw_index):
    if (data["print_source"]["id"] != "spi-sep1979-scan"
            or data["print_source"]["sha256"] != SCAN_SHA
            or data["retyping_source"] != {"id": "spi-sep1979", "sha256": RETYPING_SHA}
            or sha256(raw_index).hexdigest() != INDEX_SHA or data["index_sha256"] != INDEX_SHA):
        raise ValueError("source revision mismatch")
    sources = {s["id"]: s for s in json.loads((BASE / "sources.json").read_bytes())["sources"]}
    for source in (data["print_source"], data["retyping_source"]):
        if any(sources[source["id"]][key] != value for key, value in source.items()):
            raise ValueError(f"registry mismatch for {source['id']}")
    if data["status"] != "assisted comparison only, independent review pending":
        raise ValueError("unexpected comparison status")
    if [(c["page"], c["column"]) for c in data["columns"]] != list(ENDS):
        raise ValueError("wrong printed columns")
    for col in data["columns"]:
        if len(col["clip_pt"]) != 4 or not re.fullmatch("[0-9a-f]{64}", col["rgb_sha256"]):
            raise ValueError("invalid print crop")
    if [x["page"] for x in data["outside_entries"]] != [1, 1, 1, 3, 4]:
        raise ValueError("missing front matter, shared heading or table reference")
    index = json.loads(raw_index)["entries"]
    last_y = 0
    for n, (row, entry) in enumerate(zip(data["entries"], index, strict=True), 1):
        page, col = next(key for key, end in ENDS.items() if n <= end)
        if n - 1 in ENDS.values():
            last_y = 0
        if (row["id"] != entry["id"] or row["locator"] != entry["target"]
                or (row["page"], row["column"]) != (page, col)
                or not last_y < row["y_pt"] < (203 if page == 4 else 767)
                or row.get("item") != (str(n - 8) if 9 <= n <= 14 else None)
                or not row["print_summary"].strip() or not row["designation"].strip()):
            raise ValueError(f"wrong print entry for {entry['id']}")
        last_y = row["y_pt"]
        position = {"page": entry["page"], "column": entry["column"]}
        if n == 91:
            position["continues"] = {"page": 3, "column": 2}
        if row["retyping"] != position:
            raise ValueError(f"wrong retyping position for {entry['id']}")
        if n in (13, 67, 109, 113):
            cont = row.get("continues", {})
            if (cont.get("page"), cont.get("column")) != (page, col + 1) or not cont.get("subject"):
                raise ValueError(f"missing continuation for {entry['id']}")
        elif "continues" in row:
            raise ValueError(f"unexpected continuation for {entry['id']}")
        if "difference" in row and not all(row["difference"].get(k) for k in ("print", "retyping", "index")):
            raise ValueError(f"incomplete comparison for {entry['id']}")
    return index


def check_pdf(path, expected):
    if sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f"PDF digest mismatch for {path}")


def check_columns(path, columns):
    import pymupdf

    with pymupdf.open(path) as document:
        for col in columns:
            page = document[col["page"] - 1]
            pix = page.get_pixmap(matrix=pymupdf.Matrix(3, 3), clip=col["clip_pt"])
            if sha256(pix.samples).hexdigest() != col["rgb_sha256"]:
                raise ValueError(f"render mismatch at p{col['page']} column {col['column']}")


def find(data, index, query):
    query = query.strip().casefold().strip("[]")
    hits = []
    for row, entry in zip(data["entries"], index, strict=True):
        label = row["locator"].casefold()
        keys = {row["id"], row["id"][-3:], label}
        keys.update(re.findall(r"\d+\.\d+[a-z]?", label))
        if query in keys:
            hits.append({**row, "index": entry})
    return hits


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    verify = commands.add_parser("check", help="check records and optionally local PDFs")
    verify.add_argument("--scan", type=Path, help="also verify print PDF and rendered columns")
    verify.add_argument("--retyping", type=Path, help="also verify retyped PDF")
    lookup = commands.add_parser("find", help="query a case, full ID or three-digit suffix")
    lookup.add_argument("query")
    args = parser.parse_args(argv)
    try:
        data = json.loads(CROSSWALK.read_bytes())
        index = check(data, INDEX.read_bytes())
        if args.command == "find":
            hits = find(data, index, args.query)
            print(json.dumps({"status": data["status"], "matches": hits}, indent=2, ensure_ascii=False))
            return 0 if hits else 1
        if args.scan:
            check_pdf(args.scan, SCAN_SHA)
            check_columns(args.scan, data["columns"])
            print("Print PDF and nine rendered columns match.")
        if args.retyping:
            check_pdf(args.retyping, RETYPING_SHA)
            print("Retyping PDF matches.")
        print(f"{len(index)} index links checked. {data['status']}.")
        return 0
    except (OSError, ImportError, KeyError, TypeError, ValueError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    raise SystemExit(main())
