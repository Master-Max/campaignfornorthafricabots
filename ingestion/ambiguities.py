"""Cross-reference live evidence issues and small chart or implementation questions."""

import argparse
import json
import re
from collections import Counter
from pathlib import Path

from .evidence import read

ROOT = Path(__file__).resolve().parents[1]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def nonblank(text):
    return isinstance(text, str) and bool(text.strip())


def _annotations(root, anchors, digest):
    evidence = root / "data/evidence"
    entries = {}
    owners = set()
    for path in [
        evidence / "pilot.json",
        *sorted((evidence / "annotations").glob("*.json")),
    ]:
        for anchor, note in read(path).items():
            require(
                anchor not in owners and anchor in anchors,
                f"Duplicate or unknown anchor {anchor}",
            )
            owners.add(anchor)
            require(note["source_sha256"] == digest, f"Stale source for {anchor}")
            readings = {r["id"]: r for r in note["readings"]}
            require(
                len(readings) == len(note["readings"]),
                f"Duplicate reading for {anchor}",
            )
            for issue in note["issues"]:
                key = f"{anchor}/{issue['id']}"
                require(key not in entries, f"Duplicate issue {key}")
                require(issue["reading"] in readings, f"Missing reading for {key}")
                reading = readings[issue["reading"]]
                entries[key] = {
                    "id": key,
                    "source": "annotation",
                    "file": str(path.relative_to(root)),
                    "anchor": anchor,
                    "reading": reading,
                    "issue": issue,
                    "rules": [anchors[anchor]],
                    "pages": [reading["page"]],
                }

    return entries


def _supplement(root, entries):
    # Links enrich an existing issue. Only a new ID can supply an issue body.
    linked = set()
    for path in sorted((root / "data/ambiguities").glob("*.json")):
        for key, extra in read(path).items():
            require(key not in linked, f"Duplicate supplement {key}")
            linked.add(key)
            require(
                extra
                and extra.keys() <= {"issue", "rules", "pages", "september", "chart"},
                f"Invalid supplement fields for {key}",
            )
            if "issue" in extra:
                require(key not in entries, f"Cannot replace annotation {key}")
                entries[key] = {
                    "id": key,
                    "source": "supplement",
                    "issue": extra["issue"],
                    "file": str(path.relative_to(root)),
                    "rules": [],
                    "pages": [],
                }
            require(key in entries, f"Unknown issue link {key}")
            entry = entries[key]
            if entry["source"] == "annotation":
                entry["links_file"] = str(path.relative_to(root))
            for field in ("rules", "pages", "september"):
                if field in extra:
                    require(
                        isinstance(extra[field], list),
                        f"Expected list for {key} {field}",
                    )
                    entry.setdefault(field, []).extend(extra[field])
            if "chart" in extra:
                chart = extra["chart"]
                require(
                    chart.startswith("data/")
                    and ".." not in Path(chart).parts
                    and (root / chart).is_file(),
                    f"Missing chart for {key}",
                )
                entry["chart"] = chart


def register(root=ROOT):
    """Load original issues, preserving the source IDs and dispositions verbatim."""
    data = root / "data"
    chunks = read(data / "chunks.json")
    last = max(c["last"] for c in chunks["chunks"])
    anchors = {r["anchor"]: r["number"] for r in read(data / "rules/index.json")}
    numbers = set(anchors.values())
    september = {
        s["id"] for s in read(data / "external/sep1979-crosswalk.json")["entries"]
    }
    entries = _annotations(root, anchors, chunks["sha256"])
    _supplement(root, entries)
    for key, row in entries.items():
        require(re.fullmatch(r"[a-z0-9-]+/[a-z0-9-]+", key), f"Invalid issue ID {key}")
        require(
            row["rules"] and set(row["rules"]) <= numbers, f"Unknown rule for {key}"
        )
        require(
            row["pages"]
            and all(type(p) is int and 1 <= p <= last for p in row["pages"]),
            f"Invalid page for {key}",
        )
        require(
            set(row.get("september", [])) <= september,
            f"Unknown September reference for {key}",
        )
        issue = row["issue"]
        require(
            nonblank(issue["description"]) and nonblank(issue["impact"]),
            f"Incomplete issue {key}",
        )
        decision = issue["disposition"]
        require(
            decision is None or nonblank(decision), f"Invalid disposition for {key}"
        )
        row["status"] = "open" if decision is None else "recorded"
        row["source_sha256"] = chunks["sha256"]
    return dict(sorted(entries.items()))


def counts(rows):
    return {
        "total": len(rows),
        **{
            field: dict(sorted(Counter(r[field] for r in rows).items()))
            for field in ("source", "status")
        },
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "id", nargs="?", help="show one complete record, e.g. fuel/segments"
    )
    parser.add_argument("--rule", help="exact rule number, e.g. 49.13")
    parser.add_argument("--page", type=int, help="original PDF page")
    parser.add_argument("--status", choices=["open", "recorded"])
    parser.add_argument("--source", choices=["annotation", "supplement"])
    parser.add_argument(
        "--search", help="case-insensitive text in the ID, issue or cited reading"
    )
    parser.add_argument("--json", action="store_true", help="full filtered records")
    parser.add_argument(
        "--check", action="store_true", help="validate and count the entire register"
    )
    args = parser.parse_args(argv)
    filtered = any(
        v is not None
        for v in (args.rule, args.page, args.status, args.source, args.search)
    )
    if args.check and (filtered or args.id):
        parser.error("--check counts all records and takes no filters")
    try:
        entries = register()
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as exc:
        parser.error(str(exc))
    if args.id:
        if filtered or args.id not in entries:
            parser.error("supply one existing ID without filters")
        result = entries[args.id]
    elif not filtered:
        result = counts(entries.values())
    else:
        result = [
            row
            for row in entries.values()
            if (args.rule is None or args.rule in row["rules"])
            and (args.page is None or args.page in row["pages"])
            and (not args.status or args.status == row["status"])
            and (not args.source or args.source == row["source"])
            and (
                not args.search
                or args.search.casefold()
                in (
                    row["id"]
                    + " "
                    + json.dumps(row["issue"], ensure_ascii=False)
                    + " "
                    + row.get("reading", {}).get("verbatim", "")
                ).casefold()
            )
        ]
        if not args.json:
            for row in result:
                print(
                    f"{row['id']} · {row['status']} · §{', '.join(row['rules'])} · "
                    f"PDF {', '.join(map(str, row['pages']))} · {row['issue']['description']}"
                )
            print(f"{len(result)} matches")
            return
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
