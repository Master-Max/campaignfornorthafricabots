"""Read, append, review and render campaign log sheets."""

import argparse
import json
import os
import re
import tempfile
from datetime import UTC, datetime
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


@cache
def forms():
    return {
        f["id"]: f
        for f in json.loads((ROOT / "data/logs/forms.json").read_text())["forms"]
    }


def new(form):
    if not isinstance(form, str) or form not in forms():
        raise ValueError(f"Unknown form {form!r}")
    return {"schema": 1, "form": form, "entries": []}


def _text(value, name, limit=4096):
    if (
        not isinstance(value, str)
        or len(value) > limit
        or re.search(
            r"[\x00-\x08\x0b-\x1f\ud800-\udfff\ufffe\uffff]", value.replace("\r", "")
        )
    ):
        raise ValueError(f"Invalid {name} text (limit {limit})")


def validate(log):
    if (
        not isinstance(log, dict)
        or set(log) != {"schema", "form", "entries"}
        or type(log["schema"]) is not int
        or log["schema"] != 1
        or not isinstance(log["entries"], list)
    ):
        raise ValueError("Expected schema 1, form and entries")
    new(log["form"])
    fields = {f["id"]: f["type"] for f in forms()[log["form"]]["fields"]}
    for entry in log["entries"]:
        if (
            not isinstance(entry, dict)
            or set(entry) != {"values", "note", "actor", "at", "turn", "stage"}
            or not isinstance(entry["values"], dict)
        ):
            raise ValueError("Invalid entry structure")
        for name in ("actor", "at", "turn", "stage"):
            _text(entry[name], name, 120)
        _text(entry["note"], "note")
        if not entry["actor"].strip() or not (entry["values"] or entry["note"].strip()):
            raise ValueError("An entry needs an actor and a note or changed fields")
        if datetime.fromisoformat(entry["at"]).tzinfo is None:
            raise ValueError("Provide a timestamp with a time zone")
        for key, value in entry["values"].items():
            if key not in fields:
                raise ValueError(f"Unknown field {key}")
            if fields[key] == "check":
                if type(value) is not bool:
                    raise ValueError(f"{key} needs a boolean")
            else:
                _text(value, key)
    return log


def append(log, *, actor, values=None, note="", turn="", stage="", at=None):
    """Append a single validated event. Return the new log without mutating its input."""
    changes = {}
    if values is not None and not isinstance(values, dict):
        raise ValueError("Expected a dictionary of field changes")
    for key, value in (values or {}).items():
        changes[key] = str(value) if type(value) in (int, float) else value
    entry = {
        "actor": actor,
        "turn": str(turn),
        "stage": str(stage),
        "values": changes,
        "note": note,
        "at": at or datetime.now(UTC).isoformat(timespec="milliseconds"),
    }
    return validate({**log, "entries": [*log["entries"], entry]})


def current(log):
    """Replay edits in entry order. Empty strings and false clear their field."""
    state = {}
    for entry in validate(log)["entries"]:
        for key, value in entry["values"].items():
            if value:
                state[key] = value
            else:
                state.pop(key, None)
    return state


def load(path):
    return validate(json.loads(Path(path).read_text(encoding="utf-8")))


def save(log, path):
    path = Path(path)
    data = json.dumps(validate(log), ensure_ascii=False, indent=2) + "\n"
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(
        dir=path.parent, delete=False, mode="w", encoding="utf-8"
    ) as stream:
        temp = Path(stream.name)
        try:
            stream.write(data)
            stream.close()
            os.replace(temp, path)
        finally:
            temp.unlink(missing_ok=True)


def render(log, *, background="native", pdf=ROOT / "source/CampaignNorthAfrica.pdf"):
    """Keep the original rendering API without loading graphics for record access."""
    from campaign.log_render import render as draw

    return draw(log, background=background, pdf=pdf)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("list")
    describe = commands.add_parser("fields")
    describe.add_argument("form", choices=forms())
    create = commands.add_parser("new")
    create.add_argument("form", choices=forms())
    write = commands.add_parser("append")
    read = commands.add_parser("review")
    draw = commands.add_parser("render")
    for cmd in (create, write, read, draw):
        cmd.add_argument("path", type=Path)
    write.add_argument("--actor", required=True)
    for arg in ("turn", "stage", "note"):
        write.add_argument("--" + arg, default="")
    write.add_argument(
        "--set", dest="changes", action="append", default=[], metavar="FIELD=VALUE"
    )
    draw.add_argument("output", type=Path)
    draw.add_argument("--background", choices=("native", "scan"), default="native")
    args = parser.parse_args()
    try:
        if args.action == "list":
            for f in forms().values():
                print(f"{f['id']:20} {len(f['fields']):4}   {f['title']}")
        elif args.action == "fields":
            print(json.dumps(forms()[args.form], indent=2, ensure_ascii=False))
        elif args.action == "new":
            args.path.parent.mkdir(parents=True, exist_ok=True)
            with args.path.open("x", encoding="utf-8") as stream:
                stream.write(json.dumps(new(args.form), indent=2) + "\n")
        else:
            log = load(args.path)
            if args.action == "review":
                print(
                    json.dumps(
                        {**log, "current": current(log)}, indent=2, ensure_ascii=False
                    )
                )
            elif args.action == "render":
                if (
                    args.output.resolve() == args.path.resolve()
                    or args.output.suffix.lower() != ".svg"
                ):
                    raise ValueError("Choose a separate .svg output file")
                args.output.write_text(
                    render(log, background=args.background), encoding="utf-8"
                )
            else:
                changes = {}
                checks = {
                    f["id"]
                    for f in forms()[log["form"]]["fields"]
                    if f["type"] == "check"
                }
                for arg in args.changes:
                    key, sep, value = arg.partition("=")
                    if not sep:
                        raise ValueError("Use --set FIELD=VALUE")
                    if key in checks:
                        if value.lower() not in ("true", "false"):
                            raise ValueError("Use true or false for checks")
                        value = value.lower() == "true"
                    changes[key] = value
                save(
                    append(
                        log,
                        actor=args.actor,
                        turn=args.turn,
                        stage=args.stage,
                        values=changes,
                        note=args.note,
                    ),
                    args.path,
                )
    except (ValueError, OSError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    main()
