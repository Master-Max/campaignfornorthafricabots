"""Query frozen chart readings with only their recorded scan corrections."""
import argparse
import hashlib
import json
import re
from copy import deepcopy
from pathlib import Path
from unicodedata import normalize

ROOT = Path(__file__).resolve().parents[1]
# Pinned identity for extracted lookups. The strict path also verifies the archive via split.
DIGEST = "836c14949c4fef1b066043e19a570256b22598d8ae2948d26844b949f53b60a5"
FIELDS = {"title", "groups", "columns", "rows", "notes", "uncertainties"}
# Bind the assessment as well as the two reader hashes it carries. A simultaneous
# change to the captures and assessment must reopen this limited scan check.
PACKETS = {
    (96, "full"): (("6.3", "15.53", "16.6"),
                   "cb63e16dcbde2677111964c1b3deb60b74843ca927d86b62ca71931fcfa7855e"),
    (97, "upper"): (("7.2", "9.4"),
                    "89e24ecc7242c17c16741a35f647ac4e24495ea8e422e4451aaca89817757cf0"),
    (97, "lower"): (("11.4", "12.6"),
                    "94a5f339cb44842b1cb0e0427e763487e8ea2ba9ffc17cb9cae5d504f7e999bd"),
    (98, "full"): (("14.6", "15.89", "27.93", "16.7", "16.8"),
                   "70992b1f691b65ef76e5fa8622f7b140136b12ee0311a04cc1a454c4da93052e"),
    (99, "full"): (("15.79",),
                   "2db50a726f2638e4be59bea12648a340782dfadcb253900a2a4c96607e167cee"),
    (100, "full"): (("17.4", "17.6", "52.8", "40.8"),
                    "f1f8629f3363ebac74a577b605c419cec71c482f5bc512b4b978f0eeeb657ab2"),
    (101, "full"): (("19.5", "39.5", "29.61"),
                    "de9332eb34614f494caf155b36115757c7dfef02bfbabc9353ff01f07f5ec247"),
    (102, "full"): (("20.3", "21.38", "22.15"),
                    "c42e53c5658d0ef401f4f884443afd29ddb553f8734f4faf31547260f7078d93"),
    (103, "full"): (("22.44", "22.8", "29.7", "27.91"),
                    "a253233d7f9310e6afe69f235e7f5272e80dd659ad3f3c9671c6e62de2a8660b"),
    (104, "full"): (("24.17",),
                    "76f73194c1a66ddea568b4bdb10c4839efd0a6fca5e7fa521296d8ec3ee7e3a5"),
    (105, "full"): (("24.18", "35.23", "38.37 A", "38.37 B", "45.6"),
                    "0a4d64c91ba4e6e429a9c29dc33ffda03e0964c9f68da56943efb831a62fb078"),
    (106, "full"): (("40.4", "42.27", "49.19", "41.39", "45.4", "46.4", "45.5"),
                    "aa082b9f78c52255bf75bef4bad26f7358b0fe82684feef890ed97e2a7337101"),
    (107, "full"): (("41.5",),
                    "adebfba727887e2b71ce8b61d6ecab4c43990a3da61ffe7dd42fda7d8836774f"),
    (108, "full"): (("41.5 key", "46.3", "50.2", "58.5"),
                    "3e457902f0868a3ee22ebf0597647a1c590abaab687eb7a43e95ac6bdcb0f0db"),
    (109, "full"): (("52.7", "54.12", "54.17", "54.2"),
                    "3eff0c3eec196300951393146b075b8a1d8db7fa64a0a7ac97849ee7b90a5f4d"),
    (110, "full"): (("54.5", "55.3"),
                    "0e3048490933b5ea26b3c35d084a92efa172bf7f8eb2e50eabe43759bc8f7044"),
    (133, "full"): (("4.46a",),
                    "2fa7128ed0ce312ca51d028f3e19ded001224a8b8d066a261949c2b3efe62668"),
    (138, "full"): (("4.47",),
                    "583eb530e740409566f8dda8e67923897734ff1176b064bb2b20d7684e4142dd"),
    (142, "supply"): (("32.47",),
                      "99e1cffaea445de6ef3ba971c3cb5d52f091be54b49fbeb834fee84870050c6a"),
    (148, "pescatori"): (("4.44b Pescatori",),
                         "336064a45e75e0b6cbbc5a94d5c10cff94dccaf988e5a61688b8723873cea0d1"),
    (149, "tank-command"): (("4.44b Libyan Tank Command",),
                            "76596be3b5c84f13fbcec645742cbc8e35577ae919cd424c9faae9d9265ed1fc"),
    (169, "c3920"): (("4.46b C3920",),
                    "46c3ddf60ee4e3b3acc0d63b23831fb9b4d6f31b7ec4d7883afb764cc380ec0d"),
    (172, "full"): (("4.48",),
                    "1612fda4f266bf47d38a586361b19f471b36bf4a75e7f1e290de6d41b6a0766e"),
    (173, "full"): (("4.49",),
                    "91ac4d8a4c3f8fdf8c4f6143866f72d38bbb5c8cd15e830042f7f346630a5361"),
    (174, "libyan"): (("19.32",),
                      "cdcbdc2bfd3cb84cf407e243880697dcc7ec752a9c99c903594fdc3404381b63"),
    (177, "supply"): (("32.46",),
                      "c53a46ed68a7c9c30e074fe13c5aa9626228e76840af2ec4bb01314808c58faa"),
    (179, "convoy"): (("56.4",),
                      "41b1774bce50627694ed72c774cd75b347445efe45630f042ea2bcb72a392b72"),
    (179, "capacity"): (("56.5",),
                        "ea9fcf0dde72954c70829f7ac3b5943839a0ae2433db559b4826770046211ee4"),
}
DEFAULT_PANELS = {97: "upper", 148: "pescatori", 179: "convoy"}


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
    if "key_for" in spec:
        require(spec["shape"] == [0, 0] and chart["notes"], "invalid standalone key")
    else:
        require(pair(spec["shape"]), "invalid shape")
    height, width = spec["shape"]
    require(isinstance(chart["title"], str) and chart["title"].strip(), "missing title")
    yield "title", chart["title"]
    for name in ("columns", "notes", "uncertainties"):
        require(strings(chart[name]), f"invalid {name}")
        blanks = spec.get("blank_columns", []) if name == "columns" else []
        require([i for i, s in enumerate(chart[name], 1) if not s.strip()] == blanks
                and all(chart[name][i - 1] == "" for i in blanks), f"invalid {name}")
        for index, value in enumerate(chart[name], 1):
            yield f"{name}/{index}", value
    require(len(chart["columns"]) == width, "column count")
    yield from group_fields(chart, spec)
    rows = chart["rows"]
    require(isinstance(rows, list) and len(rows) == height, "row count")
    for i, row in enumerate(rows, 1):
        require(strings(row) and len(row) == width, f"invalid row {i}")
        for j, value in enumerate(row, 1):
            yield f"rows/{i}/{j}", value


def group_fields(chart, spec):
    """Check the repeated address ranges in each capture against the assessed axes."""
    height, width = spec["shape"]
    spans = spec.get("capture_group_spans", spec["group_spans"])
    groups = chart["groups"]
    # Some readers also index section headings that run down the page.
    sections = spec.get("section_rows", [])
    if "row_group_spans" in spec:
        rows = spec["row_group_spans"]
        offset = spec.get("weapon_header_count", 0)
        if offset:
            require(offset == 3 and len(groups) in (10, 15), "weapon header count")
            for i, group in enumerate(groups[:offset], 1):
                require(group.keys() == {"label", "columns"} and strings(group["columns"])
                        and len(group["columns"]) == width - 1, "weapon scale")
                yield f"groups/{i}", group
            require(groups[2]["columns"] == chart["columns"][:-1], "bomb scale")
            groups = groups[offset:]
            if len(groups) == 12:
                # B repeats a row range for each target printed in a shared block.
                rows = [span for span, count in zip(rows, (3, 1, 1, 1, 1, 4, 1), strict=True)
                        for _ in range(count)]
        require(not spans and not sections and isinstance(groups, list) and isinstance(rows, list)
                and len(groups) == len(rows), "row group count or mixed axes")
        end = 0
        for i, (group, span) in enumerate(zip(groups, rows), 1):
            shared = offset and i > 1 and span == rows[i - 2]
            require(pair(span) and (shared or span[0] == end + 1) and span[0] <= span[1] <= height
                    and isinstance(group, dict) and group.keys() == {"label", "first_row", "last_row"}
                    and isinstance(group["label"], str) and group["label"].strip()
                    and pair([group["first_row"], group["last_row"]])
                    and [group["first_row"], group["last_row"]] == span, "invalid row group span")
            end = span[1]
            yield f"groups/{i + offset}", group
        require(end == height, "incomplete row groups")
        return
    if sections and groups:
        require(not spans, "mixed group axes")
        spans = [[1, width]] * len(sections)
    require(isinstance(groups, list) and isinstance(spans, list)
            and len(spans) == len(groups), "group count")
    truck = "54.2" in spec.get("cases", [])
    if truck:
        require(spans == [[2, 4], [5, 11], [5, 7], [8, 11]], "invalid truck group spans")
    end = 0
    for index, (group, span) in enumerate(zip(groups, spans), 1):
        if truck and index == 3:
            end = 4  # The two lower headings partition the capacity span.
        require(pair(span) and end < span[0] <= span[1] <= width, "invalid group span")
        end = span[1]
        label = group
        if isinstance(group, dict):
            name = "span" if truck and "span" in group else "columns"
            require(group.keys() == {"label", name}
                    and group[name] == chart["columns"][span[0] - 1:end],
                    "group columns differ from span")
            label = group["label"]
        require(isinstance(label, str) and label.strip(), "invalid group label")
        yield f"groups/{index}", group
        if sections:
            end = 0


def split_refit(a):
    """Align A's two rows with the separate panels, retaining its note and range text."""
    parts = dict(a)
    table = parts.pop("38.37", {})
    require(table.keys() == FIELDS and len(table["groups"]) == len(table["notes"]) == 2
            and len(table["rows"]) == 2 and table["rows"][0][4:] == [""] * 4
            and not {"38.37 A", "38.37 B"} & parts.keys(), "refit panel layout")
    countries, rolls = [group["columns"] for group in table["groups"]]
    require(len(countries) == 3 and len(rolls) == 7 and table["columns"] == [
        "", *[f"{country} / {roll}" for country, roll in zip(countries, rolls)], *rolls[3:]],
        "combined refit headings")
    for i, (case, columns) in enumerate((("38.37 A", ["", *countries]),
                                         ("38.37 B", ["Dice Roll:", *rolls]))):
        parts[case] = dict(table, columns=columns, groups=[table["groups"][i]],
                           rows=[table["rows"][i][:4] if i == 0 else table["rows"][i]],
                           notes=[table["notes"][i]],
                           uncertainties=[] if i else table["uncertainties"])
    return parts


def qualify_panel(specs, capture):
    """Give a separately captured sheet its own lookup ID under a shared chart number."""
    if len(specs) == 1:
        case, spec = next(iter(specs.items()))
        if "printed_case" in spec:
            printed = spec["printed_case"]
            require(isinstance(capture, dict) and capture.keys() == {printed},
                    "expected the printed chart identifier")
            return {case: capture[printed]}
    return capture


def compare(specs, a, b):
    """Retain both raw values for every differing address, including missing notes."""
    a, b = qualify_panel(specs, a), qualify_panel(specs, b)
    combined = None
    if "38.37 A" in specs:
        require("38.37" in a, "missing combined refit table")
        combined = a["38.37"]["columns"]
        a = split_refit(a)
    require(all(isinstance(c, dict) and c.keys() == specs.keys() for c in (a, b)),
            "chart identifiers differ from packet")
    differences = []
    for case, spec in specs.items():
        left, right = (dict(fields(c[case], spec)) for c in (a, b))
        if combined is not None and "capture_paths" in spec:
            differences.append({"chart": case, "field": "columns",
                                "a": combined, "b": b[case]["columns"]})
        for key in left | right:
            if left.get(key) != right.get(key):
                differences.append({"chart": case, "field": key,
                                    "a": left.get(key), "b": right.get(key)})
    return differences


def check_notes(chart, spec):
    """Check body, header and result-key references without inventing new notes."""
    body, headers = spec["markers"], spec.get("header_markers", {})
    key = spec.get("note_markers", {})
    labels = spec.get("marker_notes", {})
    require(labels.keys() <= body.keys(), "unknown note marker")
    markers = {"*", "†", "‡"} | body.keys() | headers.keys() | key.keys()
    # In the Axis keys, one to four adjacent stars denote distinct notes.
    if "**" in body:
        texts = chart["columns"] + chart["notes"] + [v for row in chart["rows"] for v in row]
        markers.update(run for text in texts for run in re.findall(r"\*+", text))

    def marked(marker, text):
        if "**" in body and marker.startswith("*"):
            return marker in re.findall(r"\*+", text)
        return marker in text

    for marker in markers:
        if marker in labels and "note_column" in spec:
            # Ordinary letters in unit names and headings are not note references.
            j = spec["note_column"]
            require(1 <= j <= len(chart["columns"]) and chart["columns"][j - 1] == "Notes",
                    "invalid note column")
            cells = [[i, j] for i, row in enumerate(chart["rows"], 1) if row[j - 1] == marker]
            columns = []
        else:
            cells = [[i, j] for i, row in enumerate(chart["rows"], 1)
                     for j, value in enumerate(row, 1) if marked(marker, value)]
            columns = [i for i, value in enumerate(chart["columns"], 1) if value and marked(marker, value)]
        if marker in labels:
            # Raised letters in the body are plain key labels. "f =" also occurs in "Inf =".
            label = labels[marker]
            require(label == normalize("NFKC", marker) + " =", "wrong note label")
            notes = [text for text in chart["notes"] if text.startswith(label)]
        else:
            notes = [f"notes/{i}" for i, text in enumerate(chart["notes"], 1) if marked(marker, text)]
        require(cells == body.get(marker, []) and all(pair(p) for p in body.get(marker, [])),
                f"marker locations for {marker}")
        require(columns == headers.get(marker, []), f"header marker locations for {marker}")
        if cells or columns:
            require(len(notes) == 1, f"missing or repeated note marker {marker}")
        else:
            require(notes == key.get(marker, []), f"result key marker locations for {marker}")
    if spec.get("cases", [None])[-1] in ("7.2", "9.4"):
        require(len(body) == len(chart["notes"]), "note count")
        for marker, note in zip(body, chart["notes"]):
            require(note.startswith(marker), "note marker")


def layout(item, spec, left, right, out):
    """Check a recorded change and return the raw disagreement paths it consumes."""
    field, a, b, scan = (item[k] for k in ("field", "a", "b", "scan"))
    if field == "weapon_headers":
        require(left["groups"][:3] == a == b == right["groups"][:3], "captured weapon headers")
        expected = deepcopy(a)
        for i in range(6, 10):
            bands = expected[0]["columns"]
            bands[i] = bands[i].replace("...", "..")
        barrage = expected[1]["columns"]
        require(barrage[3] == "7,8,9,10" and barrage[-2:] == ["1+", ""], "barrage alignment")
        barrage[3] = "7,89,10"
        require(scan == expected, "printed weapon headers")
        out[field] = expected
        return []
    if field == "target_groups":
        merged = []
        for group in right["groups"][3:]:
            if merged and merged[-1]["first_row"] == group["first_row"]:
                require(merged[-1]["last_row"] == group["last_row"], "shared target range")
                merged[-1]["label"] += ", " + group["label"]
            else:
                merged.append(group.copy())
        require(left["groups"][3:] == a == scan == merged and right["groups"][3:] == b,
                "target group alignment")
        out["groups"] = merged
        return [f"groups/{i}" for i in range(4, len(right["groups"]) + 1)]
    if field == "dash_glyph":
        require((a, b, scan) == ("-", "–", "-"), "dash glyph")
        paths = []
        for i, row in enumerate(left["rows"]):
            for j, value in enumerate(row):
                if value == a:
                    require(right["rows"][i][j] == b, "dash mask")
                    paths.append(f"rows/{i+1}/{j+1}")
        require(len(paths) == item["count"], "dash count")
        return paths
    if (item["chart"], field) == ("41.5 key", "notes"):
        require(left[field] == a and right[field] == b and len(a) == 1 and len(b) == 2
                and a[0].replace("'", "’") == "Key: " + " ".join(b), "bombardment key")
        text = a[0].replace("'", "’").replace("Ground Support", "GroundSupport")
        text = text.replace("Port by that number", "Porft by that nujber")
        text = text.replace("Battalion-equivalents", "Batrtalion-equivalents")
        require(scan == [text], "printed bombardment key")
        out[field] = [text]
        return ["notes/1", "notes/2"]
    if (item["chart"], field) == ("46.3", "notes"):
        require(left[field] == a == scan and len(a) == 1 and right[field] == b
                and b == [spec["column_group"]["label"], *a], "flak heading or note")
        return ["notes/1", "notes/2"]
    if (item["chart"], field) == ("54.5", "columns/1"):
        require(left["columns"] == [a, "Equivalent"] and right["columns"] == [b, "Equivalent"]
                and a == scan == "Item or transport" and b == "Item or method",
                "equivalent weights lookup label")
        return [field]
    if item["chart"] == "55.3" and field in ("notes/4", "notes/5", "notes/6"):
        index = int(field[-1]) - 1
        require(left["notes"][index] == a == scan and right["notes"][index] == b
                and a[0] == "*†‡"[index - 3] and b == a[0] + " " + a[1:],
                "port marker spacing")
        return [field]
    if (item["chart"], field) == ("4.46a", "notes/1"):
        require(left["notes"][0] == right["notes"][0] == a == b
                and a.startswith("Key: CPA = Capability Point Allowance.")
                and scan == a.replace("Allowance", "Alowance", 1), "printed CPA key")
        out["notes"][0] = scan
        return []
    if item["chart"] in ("4.47", "4.48") and field == "columns/8":
        require(left["columns"][7] == right["columns"][7] == a == b == "Close Assault Off/Def"
                and scan == "Close Assasult Off/Def", "printed assault heading")
        out["columns"][7] = scan
        return []
    if (item["chart"], field) == ("4.48", "rows/1/6"):
        require(left["rows"][0][5] == right["rows"][0][5] == a == b == "–"
                and scan == "", "CV 33 blank vulnerability")
        out["rows"][0][5] = scan
        return []
    if item["chart"] in ("4.48", "4.49") and re.fullmatch(r"notes/[1-5]", field):
        index = int(field[-1]) - 1
        require(left["notes"][index] == a and right["notes"][index] == b, "Axis key text")
        if item["chart"] == "4.48":
            expected = (a.replace("'R'", "‘R’").replace("'0'", "‘0’") if index == 0
                        else a.replace("proved to be one", "proved to the one"))
            require(index < 2 and a != b and scan == b == expected, "Italian key")
        elif index == 0:
            require(a == b and scan == a.replace("(R)", "(“R”)").replace("(0)", "(“0”)")
                    .replace("from using", "fromusing"), "German BAR key")
        else:
            require(a.startswith("*" * index + " ") and b == a[:index] + a[index + 1:]
                    and scan == b.replace("the beginning", "thee beginning"), "German marker note")
        out["notes"][index] = scan
        return [field] if a != b else []
    if (item["chart"], field) == ("4.47", "notes/2"):
        require(left["notes"][1] == a and right["notes"][1] == b == scan
                and a.startswith("* US tank.") and b == "*" + a[2:],
                "US tank note spacing")
        out["notes"][1] = scan
        return [field]
    if (item["chart"], field) == ("32.46", "notes/1"):
        require(left["notes"] == [a] and right["notes"] == [b] and scan == a
                and a.startswith("#Supply") and b == "# " + a[1:], "Axis supply key spacing")
        return [field]
    if item["chart"] in ("24.18", "32.47", "45.6") and field == "notes":
        expected = a[:]
        joined = " ".join(a)
        if item["chart"] == "45.6":
            require(len(a) == 4 and "comabt" in a[1], "recovery key")
            joined = joined.replace("comabt", "combat")
            expected[2] = a[2].replace("permanently", "permenently")
            expected[3] = a[3].replace("performed on", "performedon")
        paths = [f"notes/{i + 1}" for i in range(len(a))]
        require(a == left[field] and b == right[field] == [joined] and scan == expected
                and paths == item["paths"], "printed key segmentation")
        out[field] = expected
        return paths
    if (item["chart"], field) == ("45.6", "columns/4"):
        require(left["columns"][3] == a == "3…6" and right["columns"][3] == b == scan == "3...6",
                "recovery range")
        out["columns"][3] = scan
        return [field]
    if item["chart"] in ("38.37 A", "38.37 B") and field == "notes/1":
        prefix = left["groups"][0]["label"] + " "
        if item["chart"] == "38.37 B":
            prefix += "Dice Roll: " + ", ".join(left["columns"][1:]) + ". "
        require(left["notes"] == [a] and right["notes"] == [b] and scan == b
                and a.replace("#…#", "#...#") == prefix + b, "refit label or modifiers")
        out["notes"] = [scan]
        return [field]
    if (item["chart"], field) == ("20.3", "notes"):
        require(left[field] == a and right[field] == b and len(a) == 10 and len(b) == 9
                and spec["header_connector"] == {"text": "Requires", "between": [1, 2]}
                and a[0] == "Requires" and a[1:-1] == b[:-1]
                and "its ratings." in a[-1] and a[-1].replace("its ratings.", "its rating.") == b[-1]
                and "Autoblinda 41’s" in a[-1]
                and scan == a[1:-1] + [a[-1].replace("Autoblinda 41’s", "Autobelinda 41’s")],
                "replacement key or header connector")
        out[field] = scan[:]
        return [f"notes/{i}" for i in range(1, len(a) + 1)]
    if (item["chart"], field) == ("22.15", "notes/1"):
        require(left["notes"] == [a] and right["notes"] == [b] and scan == a and a != b
                and a.replace("Squadron. Only German", "Squadron; Only German") == b,
                "vehicle repair punctuation")
        return [field]
    if field == "title" or re.fullmatch(r"(columns|notes)/[1-9][0-9]*", field):
        require(dict(fields(left, spec)).get(field) == a == scan
                and dict(fields(right, spec)).get(field) == b and a != b
                and a.replace("Manuever", "Maneuver").replace("MANUEVER", "MANEUVER") == b,
                "unexpected spelling difference")
        return [field]
    if field == "column_order":
        require(left["columns"] == right["columns"] and left["columns"][0] == a == b
                and scan == [*range(2, len(left["columns"]) + 1), 1], "column order")
        out["columns"] = [left["columns"][i - 1] for i in scan]
        out["rows"] = [[row[i - 1] for i in scan] for row in left["rows"]]
        return []
    if field == "columns":
        require(left[field] == right[field] == a == b and isinstance(scan, list)
                and (not scan or (len(scan) == len(a) and all(
                    x is None or x == y for x, y in zip(scan, a)))), "unexpected lookup headings")
        out["lookup_columns"], out[field] = a[:], scan[:]
        return []
    if field == "groups":
        require(left[field] == a == [] and scan == spec["section_rows"]
                and b == [g["label"] for g in right[field]] and len(b) == len(scan),
                "section groups")
        for index, label in zip(scan, b):
            require(left["rows"][index - 1][0] in (label + ":", label + " " + left["columns"][0]),
                    "section heading")
        return [f"groups/{i}" for i in range(1, len(b) + 1)]
    if field == "uncertainties":
        require(left[field] == a and right[field] == b and scan == [], "unknown uncertainty")
        out[field] = []
        return [f"uncertainties/{i + 1}" for i in range(max(len(a), len(b)))
                if a[i:i+1] != b[i:i+1]]
    if field == "range_separator":
        require((a, b, scan) == ("…", "...", "..."), "range separator")
        paths = []
        for i, row in enumerate(left["rows"]):
            for j, value in enumerate(row):
                if a in value:
                    printed = value.replace(a, scan)
                    require(re.fullmatch(r"[0-9]+…[0-9]+", value)
                            and right["rows"][i][j] == printed, "range endpoints")
                    out["rows"][i][j] = printed
                    paths.append(f"rows/{i+1}/{j+1}")
        require(len(paths) == item["count"], "range count")
        return paths
    if field == "notes":
        start = len(left[field])
        end = len(right[field])
        if item["chart"] == "4.46b C3920":
            paths = ["notes/1", "notes/2", "notes/3"]
            require(a == b == paths and scan == "b:notes/1-3" and start == end == 4
                    and " ".join(left[field][:2]) == right[field][0]
                    and left[field][2] == " ".join(right[field][1:3])
                    and left[field][3] == right[field][3], "Italian unit key segmentation")
            out[field] = right[field][:]
            return paths
        if item["chart"] == "22.8":
            paths = [f"notes/{i}" for i in range(1, 5)]
            require(a == paths and b == paths[:3] and scan == "b:notes/1-3"
                    and (start, end) == (4, 3)
                    and right[field] == [" ".join(left[field][:2])] + left[field][2:],
                    "repair key segmentation")
            out[field] = right[field][:]
            return paths
        paths = [f"notes/{i}" for i in range(start, end + 1)]
        prefix = "Notes: " if item["chart"] == "24.17" else ""
        require(a == paths[:1] and b == paths and end > start
                and left[field] == right[field][:start-1] + [prefix + " ".join(right[field][start-1:])]
                and scan in (f"a:notes/{start}", f"b:notes/{start}-{end}"), "note segmentation")
        out[field] = right[field][:] if scan.startswith("b:") else left[field][:]
        return paths
    match = re.fullmatch(r"rows/([1-9][0-9]*)/([1-9][0-9]*)", field)
    require(match, f"unrecognized resolution {field}")
    i, j = (int(x) - 1 for x in match.groups())
    require(left["rows"][i][j] == a and right["rows"][i][j] == b
            and isinstance(scan, str) and scan.strip() and (a == b or scan in (a, b)),
            "stale text reading")
    out["rows"][i][j] = scan
    return [field] if a != b else []


def reconcile(meta, charts, differences):
    """Apply the assessed scope in memory. No arbitrary per-field override is allowed."""
    require(meta.get("canonical_reader", "a") == "a", "unsupported canonical reader")
    if "reading_sha256" in meta:
        require(differences == compare(meta["charts"], **charts), "stale differences")
    charts = {r: qualify_panel(meta["charts"], capture) for r, capture in charts.items()}
    original = charts["a"]
    if "38.37 A" in meta["charts"]:
        charts = dict(charts, a=split_refit(original))
    result = deepcopy(charts["a"])
    remaining = {(d["chart"], d["field"]) for d in differences}
    resolved = set()
    if "15.79" in result:
        require(meta["charts"]["15.79"]["group_spans"] == [[2, 16], [17, 19]],
                "unexpected differential spans")
        require(differences == compare(meta["charts"], **charts), "stale close assault differences")
        retreat = {"rows/23/1": ("Retreat: 1Hex", "Retreat: 1 Hex"),
                   "rows/23/2": ("", "-"), "rows/24/2": ("", "-"), "rows/25/2": ("", "-")}
        readings = {d["field"]: (d["a"], d["b"]) for d in differences}
        require(readings.keys() == retreat.keys() | {"notes/5"},
                "unexpected close assault differences")
    for item in meta.get("resolutions", []):
        case, field = item["chart"], item["field"]
        require((case, field) not in resolved and item["reason"].strip(), "invalid resolution")
        resolved.add((case, field))
        left, right = (charts[r][case] for r in "ab")
        if case in ("38.37 A", "38.37 B") and field == "columns":
            require(item["a"] == original["38.37"]["columns"]
                    and left[field] == right[field] == item["b"] == item["scan"],
                    "refit panel headings")
            remaining.remove((case, field))
        elif case == "15.79":
            require((case, field) in remaining and readings[field] == (item["a"], item["b"]),
                    "stale close assault resolution")
            if field == "notes/5":
                require(len(left["notes"]) == len(right["notes"]) == 5
                        and item["scan"] is None, "invalid layout annotation")
                result[case]["notes"].pop()
            else:
                require(readings[field] == retreat[field]
                        and item["scan"] == item["a"], "invalid retreat resolution")
            remaining.remove((case, field))
        elif field.startswith("groups/"):
            require((case, field) in remaining, "stale group resolution")
            index = int(field.split("/")[1]) - 1
            group = left["groups"][index]
            other = right["groups"][index]
            require(isinstance(group, dict) and group == item["a"] and other == item["b"]
                    and group["label"] == item["scan"],
                    "group label or captured columns differ")
            if case == "54.2":
                require("span" in group and other == {"label": group["label"], "columns": group["span"]},
                        "truck heading or columns differ")
            else:
                require(other == group["label"], "group label differs")
            result[case]["groups"][index] = group["label"]
            remaining.remove((case, field))
        elif (case, field) == ("12.6", "rows/1-13/1-9"):
            require(item["a"] == item["b"] == ".." and item["scan"] == "...",
                    "unexpected range correction")
            ranges = dashes = 0
            for i, row in enumerate(result[case]["rows"], 1):
                for j, value in enumerate(row[:9], 1):
                    if (i, j) == (3, 3):
                        require(value == "66", "expected the single 66")
                    elif value == "-":
                        dashes += 1
                    else:
                        require(re.fullmatch(r"[1-6]{2}\.\.[1-6]{2}", value), "invalid range")
                        row[j - 1] = value.replace("..", "...")
                        ranges += 1
            require((ranges, dashes) == (85, 31), "unexpected range count")
        else:
            for path in layout(item, meta["charts"][case], left, right, result[case]):
                require((case, path) in remaining, f"stale resolution {case} {path}")
                remaining.remove((case, path))
    require(not remaining, "unaccounted disagreements " + json.dumps(differences, ensure_ascii=False))
    for case, chart in result.items():
        spec = meta["charts"][case]
        require(not chart["uncertainties"], f"{case} unresolved: {chart['uncertainties']}")
        spans = zip([] if "row_group_spans" in spec else chart["groups"],
                    spec["group_spans"], strict=True)
        for index, (group, (first, last)) in enumerate(spans):
            if isinstance(group, dict):
                require(group["columns"] == chart.get("lookup_columns", chart["columns"])[first-1:last],
                        "incorrect final group span")
                chart["groups"][index] = group["label"]
        check_notes(chart, spec)
    # Shared capture errors produce no A/B difference. Pin the corrected output too.
    if "reading_sha256" in meta:
        content = json.dumps(result, ensure_ascii=False, sort_keys=True).encode()
        require(hashlib.sha256(content).hexdigest() == meta["reading_sha256"], "changed reading")
    else:
        expected = {"6.3", "15.53", "11.4", "12.6", "15.79"} & result.keys()
        expected.update(case for case, chart in charts["a"].items()
                        if any(isinstance(group, dict) for group in chart["groups"]))
        require({case for case, _ in resolved} == expected, "missing scan resolution")
    return result


def verify_crop(pdf, page, meta):
    """Check the physical source only for an explicit CLI audit or strict API call."""
    if not pdf.is_file():
        raise FileNotFoundError(pdf)
    import pymupdf
    from .split import check_source

    check_source(pdf)
    crops = [(page, meta)]
    if "key_source" in meta:
        key = meta["key_source"]
        crops.append((key["page"], key))
    with pymupdf.open(pdf) as doc:
        for number, crop in crops:
            require(type(number) is int and 1 <= number <= len(doc), "invalid crop page")
            source = doc[number - 1]
            clip = pymupdf.Rect(crop["clip"])
            require(not clip.is_empty and source.rect.contains(clip), "invalid crop")
            pixmap = source.get_pixmap(matrix=pymupdf.Matrix(3, 3), clip=clip)
            require(hashlib.sha256(pixmap.samples).hexdigest() == crop["crop_sha256"],
                    f"crop digest mismatch on page {number}")
            if "reader_png_sha256" in crop:
                require(hashlib.sha256(pixmap.tobytes("png")).hexdigest() == crop["reader_png_sha256"],
                        f"reader PNG digest mismatch on page {number}")


def manifest_readings(folder, meta):
    """Verify the frozen multi-clip source and both readers before comparing fields."""
    raw = (folder / "manifest.json").read_bytes()
    require(hashlib.sha256(raw).hexdigest() == meta["manifest_sha256"], "changed chart manifest")
    manifest = json.loads(raw, object_pairs_hook=unique)
    pages = ([p["page"] for p in manifest["pages"]] if "pages" in manifest else [manifest["page"]])
    require(pages[0] == meta["page"] and manifest["source_sha256"] == DIGEST
            and manifest["source_revision"] == meta["source_revision"] and manifest["scale"] == 3
            and manifest["source"] == "source/CampaignNorthAfrica.pdf", "wrong chart source")
    meta["clips"] = manifest["clips"]
    require({c.get("page", meta["page"]) for c in meta["clips"]} == set(pages), "wrong clip pages")
    readings = []
    for reader in "ab":
        raw = (folder / f"{reader}.json").read_bytes()
        require(hashlib.sha256(raw).hexdigest() == meta["readers"][reader], "changed chart reader")
        entry = json.loads(raw, object_pairs_hook=unique)
        require(entry.pop("reader") == reader and entry.pop("manifest_sha256") == meta["manifest_sha256"],
                "wrong chart reader or manifest")
        readings.append(entry)
    return readings


def italian_ratings(folder, meta):
    """Use the same ten columns for selected rows on either side of the page break."""
    readings = manifest_readings(folder, meta)
    spec = meta["charts"]["4.46b C3920"]
    clips = [c["file"] for c in meta["clips"]]
    require([name for name in clips if name in spec["row_clips"]] == spec["row_clips"],
            "missing Italian rating row clip")
    charts = {}
    for reader, entry in zip("ab", readings, strict=True):
        headings = entry.pop("headings")
        require(headings.keys() == {"169", "170"} and headings["169"] == headings["170"],
                "Italian unit headings differ")
        charts[reader] = {spec["printed_case"]: dict(entry, columns=headings["169"])}
    meta["reader_differences"] = compare(meta["charts"], **charts)
    return reconcile(meta, charts, meta["reader_differences"])


def formation_diagram(folder, meta):
    """Compare the two nested symbol readings at one-based addresses."""
    readings = manifest_readings(folder, meta)

    decisions = {r["field"]: r for r in meta["resolutions"]}
    require(len(decisions) == len(meta["resolutions"]), "duplicate formation decision")
    differences = []

    def merge(a, b, path=""):
        if a == b:
            return a
        if isinstance(a, dict):
            require(a.keys() == b.keys(), "different diagram fields")
            return {k: merge(v, b[k], f"{path}/{k}" if path else k) for k, v in a.items()}
        if isinstance(a, list) and path != "uncertainties":
            return [merge(l, r, f"{path}/{i}") for i, (l, r) in enumerate(zip(a, b, strict=True), 1)]
        decision = decisions.pop(path, None)
        require(decision and decision["chart"] == "19.32" and decision["reason"].strip()
                and (a, b) == (decision["a"], decision["b"])
                and (decision["scan"] == [] if path == "uncertainties" else decision["scan"] in (a, b)),
                f"unresolved formation difference at {path}")
        differences.append(dict(chart="19.32", field=path, a=a, b=b))
        return decision["scan"]

    data = merge(*readings)
    require(not decisions and not data["uncertainties"], "incomplete formation reconciliation")
    rows = data["rows"]
    require([c["file"] for c in meta["clips"]] ==
            ["heading.png"] + [r["file"] for r in rows + data["key"]], "formation clip mismatch")
    meta["reader_differences"] = differences
    charts = {"19.32": dict(title=data["title"], columns=data["headings"], groups=[],
                           rows=[[r["unit"], r["composition"]] for r in rows],
                           notes=[dict(file=r["file"], text=r["text"], inline=r["inline"]) for r in rows],
                           key=data["key"], uncertainties=[])}
    content = json.dumps(charts, ensure_ascii=False, sort_keys=True).encode()
    require(hashlib.sha256(content).hexdigest() == meta["reading_sha256"], "changed formation reading")
    return charts


def load(page=None, root=ROOT, *, case=None, panel=None, verify_source=True):
    """Verify a packet and, by default, its original PDF. The CLI opts out for routine lookup."""
    require(type(verify_source) is bool, "invalid verification mode")
    require(page is None or type(page) is int, "invalid page")
    if case is None:
        if page is None:
            page = 96 if panel == "full" else 97
        if panel is None:
            panel = DEFAULT_PANELS.get(page)
    choices = [key for key, (ids, _) in PACKETS.items()
               if (case is None or case in ids) and (page is None or page == key[0])
               and (panel is None or panel == key[1])]
    require(len(choices) == 1, "unknown chart or incompatible page/panel")
    page, panel = choices[0]
    ids, digest = PACKETS[page, panel]
    folder = root / "data/chart-readings" / f"p{page:03d}"
    prefix = f"{panel}-" if page in DEFAULT_PANELS and panel != DEFAULT_PANELS[page] else ""
    path = folder / f"{prefix}assessment.json"
    assessment = path.read_bytes()
    meta = json.loads(assessment, object_pairs_hook=unique)
    require(type(meta["page"]) is int and meta["page"] == page and page > 0, "wrong page")
    require(meta.get("source_sha256", DIGEST) == DIGEST, "wrong assessment source")
    require(meta["readers"].keys() == {"a", "b"}, "expected readers a and b")
    require(meta["charts"] and meta["disposition"].strip(), "empty assessment")
    if verify_source and "manifest_sha256" not in meta:
        verify_crop(root / "source/CampaignNorthAfrica.pdf", page, meta)
    require(hashlib.sha256(assessment).hexdigest() == digest, "changed assessment digest")
    require(tuple(meta["charts"]) == ids, "wrong charts for packet")
    meta.update(panel=panel, source_verified=verify_source, assessment=path.relative_to(root).as_posix(),
                assessment_sha256=digest)
    if "manifest_sha256" in meta:
        charts = italian_ratings(folder, meta) if page == 169 else formation_diagram(folder, meta)
        if verify_source:
            for clip in meta["clips"]:
                verify_crop(root / "source/CampaignNorthAfrica.pdf", clip.get("page", page), clip)
        return meta, charts
    # The p. 149 captures identify the encoded PNG instead of its RGB samples.
    crop = meta.get("reader_png_sha256", meta["crop_sha256"])
    charts = {}
    changed = []
    for reader in ("a", "b"):
        raw = (folder / f"{prefix}{reader}.json").read_bytes()
        if hashlib.sha256(raw).hexdigest() != meta["readers"][reader]:
            changed.append(reader)
        entry = json.loads(raw, object_pairs_hook=unique)
        charts[reader] = entry.pop("charts")
        require(type(entry["page"]) is int and entry == {
            "reader": reader, "page": page, "source_sha256": DIGEST, "crop_sha256": crop
        }, f"wrong identity or source for {reader}")
    differences = compare(meta["charts"], **charts)
    if changed:
        raise ValueError(f"changed reader digests {changed}, disagreements "
                         + json.dumps(differences, ensure_ascii=False))
    for chart_id, spec in meta["charts"].items():
        require(strings(spec["cases"]) and chart_id in spec["cases"]
                and spec["unit"].strip() and spec["finding"].strip(), "missing chart context")
    meta["reader_differences"] = differences
    reconciled = reconcile(meta, charts, differences)
    if page == 107:
        ref = meta["charts"]["41.5"]["key_reference"]
        packet = load(ref["page"], root, case=ref["case"], verify_source=verify_source)
        key = report(*packet, ref["case"])
        require(key["key_for"] == {"page": page, "case": "41.5"}, "wrong bombardment key")
        for marker, label in ref["markers"].items():
            require(sum(g["label"].endswith(marker) for g in reconciled["41.5"]["weapon_headers"]) == 1
                    and label in key["notes"][0], "missing weapon key marker")
        meta["linked_key"] = key
    return meta, reconciled


def report(meta, charts, case=None, row=None, column=None):
    result = {"page": meta["page"], "panel": meta["panel"], "disposition": meta["disposition"],
              "source_verified": meta["source_verified"],
              "assessment": meta["assessment"], "assessment_sha256": meta["assessment_sha256"]}
    if "source_coverage" in meta:
        result["source_coverage"] = meta["source_coverage"]
    if case is None:
        require(row is None and column is None, "specify a chart")
        if "19.32" in charts:
            diagram = charts["19.32"]
            result.update(keys=len(diagram["key"]),
                          symbols=sum(len(cell) for r in diagram["rows"] for cell in r)
                          + sum(len(n["inline"]) for n in diagram["notes"])
                          + sum(1 + len(k["inline"]) for k in diagram["key"]))
        return dict(result, charts=len(charts), rows=sum(len(c["rows"]) for c in charts.values()),
                    cells=sum(len(r) for c in charts.values() for r in c["rows"]),
                    notes=sum(len(c["notes"]) for c in charts.values()),
                    reader_differences=len(meta["reader_differences"]),
                    resolutions=len(meta.get("resolutions", [])), disagreements=0)
    require(case in charts, "unknown chart")
    chart = charts[case]
    result.update(chart, case=case, **meta["charts"][case])
    if "linked_key" in meta:
        result["linked_key"] = meta["linked_key"]
    if case == "54.5":
        result["lookup_columns"], result["columns"] = chart["columns"], []
    if "amendments" in meta:
        result["amendments"] = meta["amendments"]
    result["source"] = {"pdf": "source/CampaignNorthAfrica.pdf", "sha256": DIGEST}
    if "clips" in meta:
        result["source"].update(clips=meta["clips"], manifest_sha256=meta["manifest_sha256"])
    else:
        result["source"].update(clip=meta["clip"], crop_sha256=meta["crop_sha256"])
        if "reader_png_sha256" in meta:
            result["source"]["reader_png_sha256"] = meta["reader_png_sha256"]
    if "key_source" in meta:
        result["source"]["key_source"] = meta["key_source"]
    result["readers"] = meta["readers"]
    result["reader_differences"] = [d for d in meta["reader_differences"] if d["chart"] == case]
    result["resolutions"] = [r for r in meta.get("resolutions", []) if r["chart"] == case]
    if row is not None:
        require(1 <= row <= len(chart["rows"]), "row out of range")
        result["row"] = row
        result["values"] = result.pop("rows")[row - 1]
        if "row_clips" in result:
            filename = result["row_clips"][row - 1]
            result["row_source"] = next(c for c in meta["clips"] if c["file"] == filename)
        for group, (first, last) in zip(chart["groups"], result.get("row_group_spans", [])):
            if first <= row <= last:
                result["row_group_heading"] = group["label"]
                if case == "54.5":
                    heading = group["label"].split(" — ", 1)[1]
                    result["columns"] = heading.split(": ")[-1].split(" / ")
    if column is not None:
        require(row is not None and 1 <= column <= len(result["values"]), "invalid row/column")
        result.update(column=column, value=result["values"][column - 1])
        headings = result["columns"]
        for start in result.get("header_rows", [12] if case == "15.79" else []):
            if row >= start:
                headings = chart["rows"][start - 1]
        result["heading"] = headings[column - 1] if headings else None
        if "weapon_headers" in chart and column < len(headings):
            result["weapon_headings"] = {g["label"]: g["columns"][column - 1]
                                         for g in chart["weapon_headers"]}
        if "column_group" in result:
            first, last = result["column_group"]["span"]
            if first <= column <= last:
                result["group_heading"] = result["column_group"]["label"]
        if "lookup_columns" in result:
            result["lookup_heading"] = result["lookup_columns"][column - 1]
        labels = [label for label, (first, last) in zip(chart["groups"], result["group_spans"])
                  if first <= column <= last]
        if labels:
            result["group_heading"] = labels[-1]
        if len(labels) > 1:
            result["group_headings"] = labels
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--page", type=int)
    parser.add_argument("--verify-source", action="store_true",
                        help="also verify the original PDF and re-render the pinned crop with PyMuPDF")
    parser.add_argument("--panel", choices=sorted({panel for _, panel in PACKETS}))
    parser.add_argument("case", nargs="?")
    parser.add_argument("row", nargs="?", type=int)
    parser.add_argument("column", nargs="?", type=int)
    args = parser.parse_args()
    try:
        packet = load(args.page, case=args.case, panel=args.panel, verify_source=args.verify_source)
        out = report(*packet, args.case, args.row, args.column)
    except (ValueError, KeyError, TypeError, AttributeError, IndexError, ImportError, OSError) as exc:
        parser.error(str(exc))
    print(json.dumps(out, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
