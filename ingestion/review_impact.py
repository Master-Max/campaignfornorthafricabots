"""Read-only S01/S02 review impact from declared evidence dependencies."""

import argparse
import json
import re
import subprocess
from collections import defaultdict, deque
from dataclasses import dataclass, field
from pathlib import Path

from campaign import evidence
from campaign.rule_inventory import BREAKS
from campaign.terrain_review import NOTES

ROOT = Path(__file__).resolve().parents[1]
INDEX = "data/evidence/index.json"
CHART = "data/terrain-review/chart.json"
SEPTEMBER = "data/external/september-1979.json"
CROSSWALK = "data/external/sep1979-crosswalk.json"
REGISTRY = "data/external/sources.json"
BATCHES = "data/evidence/annotations"
PILOT = "data/evidence/pilot.json"
NOTES_PAGE, NOTES_HEADING = next(
    (page, heading) for page, breaks in BREAKS.items()
    for heading, kind, _ in breaks if kind == "designers-notes"
)


class Snapshot:
    """Use one pinned commit throughout a read, or a tree with repository paths."""

    def __init__(self, root=ROOT, revision=None):
        self.root = Path(root)
        self.commit = None
        if revision is not None:
            self.commit = self.git("rev-parse", "--verify", "--end-of-options",
                                   revision + "^{commit}").strip()
            self.paths = set(self.git("ls-tree", "-r", "--name-only", self.commit,
                                      "--", "data").splitlines())

    def git(self, *args):
        return subprocess.check_output(
            ["git", *args], cwd=self.root, encoding="utf-8", stderr=subprocess.PIPE
        )

    def text(self, path):
        if self.commit:
            return self.git("show", f"{self.commit}:{path}") if path in self.paths else None
        file = self.root / path
        return file.read_text(encoding="utf-8") if file.is_file() else None

    def read(self, path):
        text = self.text(path)
        if text is None:
            return None
        result = json.loads(text, object_pairs_hook=evidence._unique)
        if not isinstance(result, dict):
            raise ValueError(f"Expected an object in {path}")
        return result

    def annotations(self):
        if self.commit:
            paths = sorted(p for p in self.paths if Path(p).parent == Path(BATCHES)
                           and p.endswith(".json"))
        else:
            paths = sorted(str(p.relative_to(self.root))
                           for p in (self.root / BATCHES).glob("*.json"))
        notes = {}
        for path in [PILOT, *paths]:
            for key, note in (self.read(path) or {}).items():
                if key in notes:
                    raise ValueError(f"Duplicate annotation {key}")
                notes[key] = note
        return notes


@dataclass
class Graph:
    inputs: dict = field(default_factory=dict)
    dependencies: dict = field(default_factory=lambda: defaultdict(set))
    problems: dict = field(default_factory=lambda: defaultdict(set))
    decisions: dict = field(default_factory=dict)

    def add(self, key, **parts):
        if not isinstance(key, str) or not key or key in self.inputs:
            raise ValueError(f"Invalid or duplicate ID {key!r}")
        self.inputs[key] = parts

    def reverse(self):
        reverse = defaultdict(set)
        for owner, targets in self.dependencies.items():
            for target in targets:
                reverse[target].add(owner)
        return reverse

    def cite(self, owner, note, records):
        for ref in note["cross_references"]:
            target = ref["target"]
            self.dependencies[owner].add(target)
            if ref["relation"] == "incoming":
                # Also track the actual citation in the opposite direction.
                self.dependencies[target].add(owner)
            if (ref["relation"] == "addendum"
                    and records.get(target, {}).get("kind") != "addendum"):
                self.problems[owner].add(f"invalid addendum {target}")
        for item in [note, *note["issues"]]:
            if item["addenda"] is None:
                self.problems[owner].add("unchecked addenda")
            for target in item["addenda"] or []:
                self.dependencies[owner].add(target)
                if records.get(target, {}).get("kind") != "addendum":
                    self.problems[owner].add(f"invalid addendum {target}")


def designer_notes_start(lines, start, end):
    """Find the standalone break in this TXT, even before block regeneration."""
    pages = [i for i, line in enumerate(lines) if line == f"PDF page {NOTES_PAGE}"]
    if len(pages) != 1 or pages[0] >= start:
        return None
    matches = []
    for i in range(pages[0] + 1, len(lines)):
        if re.fullmatch(r"PDF page \d+", lines[i]):
            break
        if lines[i] == NOTES_HEADING:
            matches.append(i)
    if len(matches) == 1 and start < matches[0] < end:
        return matches[0]
    return None


def add_transcripts(graph, tree, records):
    # A heading-only index cannot detect corrections to an indexed addendum's prose.
    files = defaultdict(list)
    for key, row in records.items():
        source = row["source"]
        path = source["text"]
        if Path(path).parent != Path("data/rules") or not path.endswith(".txt"):
            raise ValueError(f"Unexpected transcript {path}")
        files[path].append((source["line"] - 1, key))
    for path, starts in files.items():
        lines = (tree.text(path) or "").splitlines()
        end = len(lines)
        for start, key in sorted(starts, reverse=True):
            if not 0 <= start < end or lines[start] != records[key]["source"]["heading"]:
                graph.problems[key].add(f"missing or stale transcript span in {path}")
            if key == "rule-65-0":
                boundary = designer_notes_start(lines, start, end)
                if boundary is None:
                    graph.problems[key].add(
                        f"missing or ambiguous {NOTES_HEADING} boundary on p. {NOTES_PAGE} in {path}"
                    )
                else:
                    end = boundary
            graph.inputs[key]["transcript"] = lines[start:end]
            end = start


def add_corrections(graph, tree):
    chart = tree.read(CHART)
    # The printed pointer is explicit even in snapshots before its annotation.
    graph.dependencies["rule-8-37"].add("chart-8-37")
    graph.dependencies["chart-8-37"].add(CHART)
    embedded = {}
    if chart is not None:
        graph.add(CHART, **{k: v for k, v in chart.items() if k != "notes"})
        for number, note in chart.get("notes", {}).items():
            graph.inputs[CHART][f"note.{number}"] = note
        if chart.get("chart") != "8.37":
            graph.problems[CHART].add("wrong terrain chart identity")
        for number in NOTES:
            note = chart.get("notes", {}).get(number) or {}
            if not note.get("text") or not note.get("attached_to"):
                graph.problems[CHART].add(f"incomplete note.{number}")
        lead = chart.get("later_lead", {})
        scan = lead.get("scan", {})
        embedded = lead.get("retyping", {}).get("entry", {})
        if not scan or not embedded:
            graph.problems[CHART].add("incomplete later correction")
        if embedded:
            graph.dependencies[CHART].add(embedded["id"])
        if scan:
            graph.dependencies[CHART].add(scan["source_id"])
            for proposal in scan["proposals"]:
                for anchor in proposal.get("related", []):
                    if anchor.startswith("rule-"):
                        graph.dependencies[anchor].add("chart-8-37")
    registry = tree.read(REGISTRY)
    for source in (registry or {}).get("sources", []):
        if source["id"] in ("spi-sep1979", "spi-sep1979-scan"):
            graph.add(source["id"], registry=source)
    later = tree.read(SEPTEMBER)
    if later is None:
        graph.problems[CHART].add(f"missing {SEPTEMBER}")
        return
    graph.add(SEPTEMBER, **{k: v for k, v in later.items() if k != "entries"})
    graph.dependencies[SEPTEMBER].add(later["source_id"])
    crosswalk = tree.read(CROSSWALK)
    if crosswalk is not None:
        for row in crosswalk["entries"]:
            graph.add(f"print/{row['id']}", comparison=row,
                      source=crosswalk["print_source"], status=crosswalk["status"])
            graph.dependencies[f"print/{row['id']}"].add(crosswalk["print_source"]["id"])
    for entry in later["entries"]:
        key = entry["id"]
        graph.add(key, correction=entry)
        if key == embedded.get("id") and embedded != entry:
            graph.problems[CHART].add(f"embedded correction differs from {key}")
        graph.dependencies[key].add(SEPTEMBER)
        if crosswalk is not None:
            graph.dependencies[key].add(f"print/{key}")
        for anchor in entry["local_anchors"]:
            graph.dependencies[anchor].add(key)
            if anchor not in graph.inputs:
                graph.problems[key].add(f"missing local anchor {anchor}")


def load(tree):
    inventory = tree.read(INDEX)
    if not inventory or inventory["schema"] != 1 or not inventory["records"]:
        raise ValueError(f"Missing, empty or unsupported {INDEX}")
    graph = Graph()
    notes = tree.annotations()
    records = {row["id"]: row for row in inventory["records"]}
    for row in inventory["records"]:
        key = row["id"]
        note = row["annotation"]
        graph.add(key, record=row, source_sha256=inventory["source_sha256"])
        if note is not None or row["status"] != "indexed":
            graph.decisions[key] = row["status"]
        if note is not None:
            graph.cite(key, note, records)
            review = note["review"]
            if review and review["digest"] != evidence.review_digest(row):
                graph.problems[key].add("stale intrinsic digest")
            if note["source_sha256"] != inventory["source_sha256"]:
                graph.problems[key].add("source hash mismatch")
        if row["status"] != evidence.status(note):
            graph.problems[key].add("inconsistent recorded status")
        if notes.get(key) != note:
            graph.problems[key].add("annotation differs from generated inventory")
            graph.inputs[key]["authoritative_annotation"] = notes.get(key)
            if key in notes:
                graph.cite(key, notes[key], records)
                graph.decisions.setdefault(key, "unbuilt")
    for key in notes.keys() - records.keys():
        graph.problems[key].add("annotation without indexed anchor")
        graph.decisions[key] = "unbuilt"
        graph.cite(key, notes[key], records)
    add_transcripts(graph, tree, records)
    add_corrections(graph, tree)
    for target in graph.reverse().keys() - graph.inputs.keys():
        graph.problems[target].add("missing dependency")
    return graph


def paths(reverse, key):
    """Return one deterministic shortest path per reachable node, including self."""
    found = {key: [key]}
    todo = deque([key])
    while todo:
        node = todo.popleft()
        for owner in sorted(reverse.get(node, ())):
            if owner not in found:
                found[owner] = [*found[node], owner]
                todo.append(owner)
    return found


def dependents(graph, key):
    reverse = graph.reverse()
    if key not in graph.inputs and key not in reverse:
        raise ValueError(f"Unknown input {key}")
    reached = paths(reverse, key)
    del reached[key]
    return {"input": key, "problems": sorted(graph.problems.get(key, ())),
            "direct": sorted(reverse.get(key, ())), "paths": reached,
            "recorded_status": {k: graph.decisions[k] for k in reached if k in graph.decisions}}


def compare(base, current):
    """Never join partial paths from different versions into a fictitious chain."""
    changes = {}
    affected = defaultdict(dict)
    before, after = base.reverse(), current.reverse()
    keys = base.inputs.keys() | current.inputs.keys() | base.problems.keys() | current.problems.keys()
    for key in sorted(keys):
        old, new = base.inputs.get(key), current.inputs.get(key)
        reasons = {}
        if old != new:
            if old is None or new is None:
                reasons["input"] = "added" if old is None else "deleted"
            else:
                reasons["changed"] = sorted(k for k in old.keys() | new.keys()
                                            if k not in old or k not in new or old[k] != new[k])
        left, right = base.dependencies.get(key, set()), current.dependencies.get(key, set())
        if left != right:
            reasons.update(added=sorted(right - left), removed=sorted(left - right))
        for label, graph in (("base", base), ("current", current)):
            if key in graph.problems:
                reasons[label + "_unresolved"] = sorted(graph.problems[key])
        if not reasons:
            continue
        for reverse, graph in ((before, base), (after, current)):
            for owner, path in paths(reverse, key).items():
                if owner in graph.decisions:
                    affected[owner][key] = path
                    changes[key] = reasons
    decisions = {
        key: {"base": base.decisions.get(key), "current": current.decisions.get(key),
              "paths": affected[key]} for key in sorted(affected)
    }
    return {"inputs": changes, "affected_annotations": decisions,
            "requires_scrutiny": [k for k, row in decisions.items()
                                  if "reviewed" in (row["base"], row["current"])]}


def summarize(result):
    if "input" in result:
        print(result["input"], *result["problems"])
        for key, path in result["paths"].items():
            print(" -> ".join(path), result["recorded_status"].get(key, ""))
        return
    print("Base", result["base"])
    for key, reasons in result["inputs"].items():
        print(key, json.dumps(reasons, sort_keys=True, ensure_ascii=False))
    print("Affected annotations", *result["affected_annotations"])
    print("Reviewed decisions requiring scrutiny", *(result["requires_scrutiny"] or ["(none)"]))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true", help="include paths and recorded statuses")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--base", metavar="REV", help="compare against a local Git commit")
    mode.add_argument("--snapshot", type=Path, metavar="DIR", help="compare against a frozen tree")
    mode.add_argument("--dependents", metavar="ID", help="trace current reverse dependencies")
    args = parser.parse_args(argv)
    try:
        current = load(Snapshot())
        if args.dependents is not None:
            result = dependents(current, args.dependents)
        else:
            tree = Snapshot(args.snapshot) if args.snapshot else Snapshot(revision=args.base)
            result = compare(load(tree), current)
            result["base"] = tree.commit or str(tree.root)
    except (ValueError, OSError, KeyError, TypeError, AttributeError, subprocess.CalledProcessError) as exc:
        parser.error(str(exc))
    if args.json:
        print(json.dumps(result, sort_keys=True, indent=2, ensure_ascii=False))
    else:
        summarize(result)
    return int(bool(result.get("requires_scrutiny")))


if __name__ == "__main__":
    raise SystemExit(main())
