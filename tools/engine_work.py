"""List dispatchable engine work from the Markdown queue. No repository writes."""

import argparse
import re
from dataclasses import dataclass
from graphlib import CycleError, TopologicalSorter
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"
STAGES = ("build", "verify", "review", "bot", "join", "integrated")
HEADER = (
    "| ID | Next | Build after | Join after | Scope and evidence | Basic bot test |"
)


@dataclass(frozen=True)
class Task:
    name: str
    stage: str
    active: bool
    build: tuple[str, ...]
    join: tuple[str, ...]
    scope: str
    bot: str


def parse(text):
    tasks = {}
    in_table = False
    for line in text.splitlines():
        if line == HEADER:
            in_table = True
            continue
        if not line.startswith("|"):
            in_table = False
            continue
        if not in_table or line.startswith("|---"):
            continue
        cells = [v.strip() for v in line.strip("|").split("|")]
        if len(cells) != 6 or not all(cells):
            raise ValueError(f"Invalid queue row {line}")
        name, state, build, join, scope, bot = cells
        if not re.fullmatch(r"[a-z][a-z0-9-]*", name) or name in tasks:
            raise ValueError(f"Invalid or duplicate task {name}")
        stage = state.removesuffix("*")
        if stage not in STAGES or state == "integrated*":
            raise ValueError(f"{name} has invalid stage {state}")
        if stage != "build" and not re.search(r"`[a-f0-9]{7,40}`", scope):
            raise ValueError(f"{name} needs the implementation revision in its scope")
        tasks[name] = Task(
            name,
            stage,
            state.endswith("*"),
            () if build == "-" else tuple(build.split()),
            () if join == "-" else tuple(join.split()),
            scope,
            bot,
        )
    if not tasks:
        raise ValueError("No engine work rows")
    return tasks


def blockers(task, tasks, gates, joining=False):
    waiting = []
    for name in task.build + (task.join if joining else ()):
        if name in gates:
            if not gates[name]:
                waiting.append(name)
        elif tasks[name].stage not in (("integrated",) if joining else STAGES[3:]):
            waiting.append(f"{name} ({tasks[name].stage})")
    return waiting


def check(tasks, gates):
    graph = {}
    for name, task in tasks.items():
        deps = task.build + task.join
        unknown = set(deps) - tasks.keys() - gates.keys()
        if unknown:
            raise ValueError(f"{name} has unknown dependencies {sorted(unknown)}")
        if len(set(deps)) != len(deps):
            raise ValueError(f"{name} repeats a dependency")
        graph[name] = deps
    try:
        tuple(TopologicalSorter(graph).static_order())
    except CycleError as exc:
        raise ValueError(f"Dependency cycle {' -> '.join(exc.args[1])}") from exc
    for task in tasks.values():
        if task.active or task.stage != "build":
            joining = task.stage == "integrated" or (
                task.stage == "join" and task.active
            )
            waiting = blockers(task, tasks, gates, joining)
            if waiting:
                raise ValueError(f"{task.name} advanced before {', '.join(waiting)}")


def ready(task, tasks, gates):
    return (
        not task.active
        and task.stage != "integrated"
        and not blockers(task, tasks, gates, task.stage == "join")
    )


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--ready", nargs="?", const="all", choices=("all", *STAGES[:-1]))
    group.add_argument(
        "--active", action="store_true", help="show already dispatched work"
    )
    group.add_argument(
        "--why", metavar="ID", help="show one task and both dependency checks"
    )
    group.add_argument(
        "--check", action="store_true", help="validate the queue and count work"
    )
    args = parser.parse_args(argv)
    try:
        tasks = parse((DOCS / "engine-work.md").read_text(encoding="utf-8"))
        backlog = (DOCS / "backlog.md").read_text(encoding="utf-8")
        gates = {
            gate: mark.lower() == "x"
            for mark, gate in re.findall(
                r"^- \[([ xX])\] \*\*Accept (G[1-5])\*\*", backlog, re.MULTILINE
            )
        }
        check(tasks, gates)
    except (OSError, ValueError) as exc:
        parser.error(str(exc))
    if args.why:
        if args.why not in tasks:
            parser.error(f"Unknown task {args.why}")
        task = tasks[args.why]
        print(f"{task.name}  {task.stage}{'*' if task.active else ''}  {task.scope}")
        print(task.bot)
        for label, joining in (("Build inputs", False), ("Join inputs", True)):
            print(
                label, ", ".join(blockers(task, tasks, gates, joining)) or "satisfied"
            )
        print("Ready now" if ready(task, tasks, gates) else "Not dispatchable")
    elif args.check:
        print(
            f"{len(tasks)} tasks, {sum(t.active for t in tasks.values())} active, "
            f"{sum(t.stage == 'integrated' for t in tasks.values())} integrated"
        )
        for stage in STAGES[:-1]:
            print(
                stage,
                sum(
                    t.stage == stage and ready(t, tasks, gates) for t in tasks.values()
                ),
                "ready",
            )
    else:
        for task in tasks.values():
            if args.active:
                if not task.active:
                    continue
            elif args.ready not in (None, "all", task.stage) or not ready(
                task, tasks, gates
            ):
                continue
            print(f"{task.stage:7} {task.name:16} {task.scope}  {task.bot}")


if __name__ == "__main__":
    main()
