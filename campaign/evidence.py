"""Build and check the versioned evidence inventory without adjudicating any rule."""

import argparse
import hashlib
import json
from collections import Counter
from datetime import datetime
from functools import cache
from pathlib import Path

import pymupdf
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data/evidence"
RULES = ROOT / "data/rules"
PDF = ROOT / "source/CampaignNorthAfrica.pdf"
STATUSES = ("indexed", "draft", "disputed", "reviewed")


def _unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"Duplicate JSON key {key}")
        result[key] = value
    return result


def read(path):
    return json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=_unique)


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def encode(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def review_digest(item):
    """Bind an independent reading to the complete pre-review record."""
    annotation = {**item["annotation"], "review": None}
    data = {**item, "annotation": annotation}
    del data["status"]
    return hashlib.sha256(
        json.dumps(
            data, sort_keys=True, separators=(",", ":"), ensure_ascii=False
        ).encode()
    ).hexdigest()


def status(annotation):
    if annotation is None:
        return "indexed"
    if any(issue["disposition"] is None for issue in annotation["issues"]):
        return "disputed"
    review = annotation["review"]
    if review is None:
        return "draft"
    return "reviewed" if review["outcome"] == "accepted" else "disputed"


@cache
def transcript(category):
    text = (RULES / f"{category}.txt").read_text(encoding="utf-8").splitlines()
    md = (RULES / f"{category}.md").read_text(encoding="utf-8")
    page = None
    pages = []
    for line in text:
        if line.startswith("PDF page "):
            page = int(line[9:])
        pages.append(page)
    return text, md, pages


def source(row):
    stem = row["category"]
    line = row["line"]
    page = row["page"]
    anchor = row["anchor"]
    lines, md, pages = transcript(stem)
    if (
        line < 1
        or line > len(lines)
        or not lines[line - 1].startswith(f"[{row['number']}]")
        or pages[line - 1] != page
    ):
        raise ValueError(f"{anchor} does not match the transcript heading or page")
    if md.count(f'id="{anchor}"') != 1:
        raise ValueError(f"Missing or ambiguous Markdown anchor {anchor}")
    ocr = f"data/ocr/{page:03}.txt"
    if not (ROOT / ocr).is_file():
        raise ValueError(f"Missing raw OCR {ocr}")
    return {
        "category": stem,
        "page": page,
        "line": line,
        "heading": lines[line - 1],
        "printed_number": row.get("printed_number"),
        "pdf": f"source/CampaignNorthAfrica.pdf#page={page}",
        "text": f"data/rules/{stem}.txt",
        "markdown": f"data/rules/{stem}.md#{anchor}",
        "ocr": ocr,
    }


def assemble():
    rows = read(RULES / "index.json")
    annotations = read(DATA / "pilot.json")
    for path in sorted((DATA / "annotations").glob("*.json")):
        batch = read(path)
        overlap = annotations.keys() & batch.keys()
        if overlap:
            raise ValueError(f"Duplicate annotation ownership: {sorted(overlap)}")
        annotations.update(batch)
    unknown = annotations.keys() - {r["anchor"] for r in rows}
    if unknown:
        raise ValueError(f"Unknown annotated anchors {sorted(unknown)}")
    records = []
    for row in rows:
        annotation = annotations.get(row["anchor"])
        records.append(
            {
                "id": row["anchor"],
                "number": row["number"],
                "title": row["title"],
                "kind": row["kind"],
                "status": status(annotation),
                "source": source(row),
                "annotation": annotation,
            }
        )
    return {
        "schema": 1,
        "source_sha256": read(ROOT / "data/chunks.json")["sha256"],
        "rules_index_sha256": digest(RULES / "index.json"),
        "records": records,
    }


def check_annotation(record, by_id, pdf, sha):
    key = record["id"]
    note = record["annotation"]
    if status(note) != record["status"]:
        raise ValueError(f"{key} has a stale status")
    if not note:
        return
    if note["source_sha256"] != sha:
        raise ValueError(f"{key} reading belongs to a different source")
    for group in ("readings", "clauses", "issues"):
        if len({obj["id"] for obj in note[group]}) != len(note[group]):
            raise ValueError(f"{key} duplicate {group} ID")
    readings = {item["id"] for item in note["readings"]}
    used = set()
    if note["readings"][0]["page"] != record["source"]["page"]:
        raise ValueError(f"{key} missing start page")
    for item in note["readings"]:
        page = item["page"]
        if page > len(pdf):
            raise ValueError(f"{key} missing page {page}")
        rect = pdf[page - 1].rect
        x, y, right, bottom = item["box_pt"]
        if not (0 <= x < right <= rect.width and 0 <= y < bottom <= rect.height):
            raise ValueError(f"{key} invalid region {item['id']}")
    for clause in note["clauses"]:
        used.update(clause["readings"])
    if used != readings:
        raise ValueError(f"{key} missing or unlinked readings {used ^ readings}")
    for ref in note["cross_references"]:
        target = by_id.get(ref["target"])
        if not target or (
            ref["relation"] == "addendum" and target["kind"] != "addendum"
        ):
            raise ValueError(f"{key} invalid reference {ref['target']}")
    addenda = set(note["addenda"] or [])
    for issue in note["issues"]:
        if issue["reading"] not in readings:
            raise ValueError(f"{key} unknown issue reading")
        addenda.update(issue["addenda"] or [])
    if any(by_id.get(id, {}).get("kind") != "addendum" for id in addenda):
        raise ValueError(f"{key} invalid addendum")
    review = note["review"]
    if review:
        if datetime.fromisoformat(review["at"]).tzinfo is None:
            raise ValueError(f"{key} independent review timestamp lacks time zone")
        if review["reviewer"].strip().casefold() == note["author"].strip().casefold():
            raise ValueError(f"{key} authors cannot review their own reading")
        if review["digest"] != review_digest(record):
            raise ValueError(f"{key} stale independent review")
        if review["outcome"] == "accepted" and (
            record["status"] != "reviewed" or note["addenda"] is None
        ):
            raise ValueError(f"{key} unresolved issues or unchecked addenda")


@cache
def validator():
    schema = read(DATA / "schema.json")
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema, format_checker=FormatChecker())


def validate(data):
    """Check relationships and provenance in addition to the JSON Schema."""
    error = next(validator().iter_errors(data), None)
    if error:
        raise ValueError(f"{error.json_path}: {error.message[:200]}")
    rows = read(RULES / "index.json")
    if digest(RULES / "index.json") != data["rules_index_sha256"]:
        raise ValueError("Rule index changed")
    if (
        data["source_sha256"] != read(ROOT / "data/chunks.json")["sha256"]
        or digest(PDF) != data["source_sha256"]
    ):
        raise ValueError("Source hash mismatch")
    records = data["records"]
    by_id = {r["id"]: r for r in records}
    if len(by_id) != len(records) or list(by_id) != [row["anchor"] for row in rows]:
        raise ValueError("Inventory differs from rule index or has duplicate IDs")
    with pymupdf.open(PDF) as pdf:
        for row, record in zip(rows, records, strict=True):
            if any(record[k] != row[k] for k in ("number", "kind", "title")) or record[
                "source"
            ] != source(row):
                raise ValueError(
                    f"{record['id']} anchor metadata differs from the rule index"
                )
            if record["source"]["page"] > len(pdf):
                raise ValueError("Missing source page")
            check_annotation(record, by_id, pdf, data["source_sha256"])


def section(records, number):
    return [r for r in records if r["number"].partition(".")[0] == str(number)]


def counts(records):
    statuses = Counter(r["status"] for r in records)
    annotations = [r["annotation"] for r in records if r["annotation"]]
    return {
        "total": len(records),
        "status": {k: statuses[k] for k in STATUSES},
        "kind": dict(Counter(r["kind"] for r in records)),
        "clauses": sum(len(a["clauses"]) for a in annotations),
        "open_issues": sum(
            issue["disposition"] is None for a in annotations for issue in a["issues"]
        ),
    }


def coverage(data):
    records = data["records"]
    sections = {}
    for i in range(1, 66):
        cases = section(records, i)
        heading = next(
            r for r in cases if r["number"] == f"{i}.0" and r["kind"] == "rule"
        )
        sections[str(i)] = {
            "title": heading["title"],
            "anchor": heading["id"],
            "pages": sorted({r["source"]["page"] for r in cases}),
            **counts(cases),
        }
    return {
        "schema": 1,
        "source_sha256": data["source_sha256"],
        "index_sha256": hashlib.sha256(encode(data).encode()).hexdigest(),
        "scope": "Entries in data/rules/index.json only. Zero coverage is implied for unindexed material.",
        **counts(records),
        "sections": sections,
        "pending_review": [
            r["id"] for r in records if r["status"] in ("draft", "disputed")
        ],
    }


def directory(report):
    out = [
        "# Evidence by section",
        "",
        f"{report['total']} indexed items · {report['status']['reviewed']} independently reviewed · {report['open_issues']} open issues in the annotated subset.",
        "",
        "Use `.venv/bin/python -m campaign.evidence section 52` for matching IDs, states, headings and source anchors. Use `show rule-52-6` for one full record. [Status guide](evidence.md) · [Coverage](../data/evidence/coverage.json)",
        "",
        "| Section | PDF start | Items | Draft | Disputed | Reviewed |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    by_id = {r["anchor"]: r for r in read(RULES / "index.json")}
    for k, row in report["sections"].items():
        src = by_id[row["anchor"]]
        state = row["status"]
        out.append(
            f"| [{k} · {row['title']}](../data/rules/{src['category']}.md#{row['anchor']}) | [{src['page']}](../source/CampaignNorthAfrica.pdf#page={src['page']}) | {row['total']} | {state['draft']} | {state['disputed']} | {state['reviewed']} |"
        )
    return "\n".join(out) + "\n"


def materialize(check=False):
    data = assemble()
    validate(data)
    report = coverage(data)
    files = {
        DATA / "index.json": encode(data),
        DATA / "coverage.json": encode(report),
        ROOT / "docs/evidence-index.md": directory(report),
    }
    for path, value in files.items():
        if check:
            if path.read_bytes() != value.encode():
                raise ValueError(f"Out of date: {path}")
        else:
            path.write_text(value, encoding="utf-8")
    return counts(data["records"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    for cmd in ("build", "check", "report"):
        commands.add_parser(cmd)
    subset = commands.add_parser("section")
    subset.add_argument("number", type=int, choices=range(1, 66))
    subset.add_argument("--offset", type=int, default=0)
    subset.add_argument("--limit", type=int, default=20)
    commands.add_parser("show").add_argument("key")
    args = parser.parse_args()
    if args.command in ("build", "check"):
        result = materialize(args.command == "check")
    elif args.command == "report":
        report = read(DATA / "coverage.json")
        result = {k: v for k, v in report.items() if k != "sections"}
    else:
        records = read(DATA / "index.json")["records"]
        if args.command == "section":
            if args.offset < 0 or args.limit < 1 or args.limit > 100:
                parser.error("Use a nonnegative offset and a limit from 1 to 100")
            matches = section(records, args.number)
            result = {
                "total": len(matches),
                "offset": args.offset,
                "records": [
                    {
                        "id": r["id"],
                        "status": r["status"],
                        "title": r["title"],
                        "page": r["source"]["page"],
                        "line": r["source"]["line"],
                        "text": r["source"]["text"],
                    }
                    for r in matches[args.offset : args.offset + args.limit]
                ],
            }
        else:
            result = [r for r in records if args.key in (r["id"], r["number"])]
            if not result:
                parser.error(f"No record for {args.key}")
    print(encode(result), end="")


if __name__ == "__main__":
    main()
