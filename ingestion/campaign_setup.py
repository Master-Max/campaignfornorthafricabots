"""Rebuild the bounded full-campaign land opening: python -m campaign.campaign_setup."""
import csv
import hashlib
import json
import re
from collections import defaultdict
from pathlib import Path

from campaign import chart_readings, export_roster, september_formations

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "engine/fixtures"
HEADER = ("record side faction label candidates arrives location formation attached_to toe source "
          "code deployed_toe").split()


def table(rows):
    if any(not cell or any(c in cell for c in "\t\n\r") for row in rows for cell in row):
        raise ValueError("empty or multiline field")
    return "".join("\t".join(row) + "\n" for row in rows)


def matruh_assignments(addenda, headquarters, infantry):
    """September 010 changes initial assignment only. OA p121 still differs."""
    rows = [row for row in addenda["entries"] if row["id"] == "sep1979-010"]
    if (len(rows) != 1 or rows[0]["locator"] != "4.44b" or rows[0]["item"] != "2"
            or rows[0]["print_summary"] != "CW 1st Buffs and 1st Hampshires assigned to "
            "Matruh Garrison at campaign and Italian scenario start."
            or "No units may be assigned" not in " ".join(headquarters.split())):
        raise ValueError("recheck Matruh assignment against September 010 and OA p121")
    # OA p122 lists both as unassigned, N and D. Preserve the printed singular
    # Hampshire and accept the extracted OCR's capital I in the Buffs ordinal.
    lines = [" ".join(line.split()) for line in infantry.splitlines()]
    for note, name, label in [("a", "1st Buffs", "1 Buffs"), ("c", "1st Hampshire", "1 Hamp")]:
        expected = f"{note} {name} {label} p N D"
        if sum(line.replace("Ist Buffs", "1st Buffs") == expected for line in lines) != 1:
            raise ValueError(f"recheck {name} with OA p122")
        yield name, label


def pescatori(axis, tank_command):
    """§§4.25, 4.45 and 60.31. Historical attachments before any §59.2 regrouping."""
    packet = (ROOT / "data/counters/readings/s02-libyan/assessment.json").read_bytes()
    if hashlib.sha256(packet).hexdigest() != "0300e75e4e43f687f121ea41410584f98e74a21e46d866ee221a48ea882bbef2":
        raise ValueError("recheck Libyan front assignments")
    division = json.loads(packet)["pescatori"]
    tank = division["catalog_only"]
    ltc = [" ".join(line.split()) for line in tank_command.splitlines()]
    if ("C3920: 2 Libyan Div (I; Att: IX(L) [T; Tvl/LTC]; Trucks: 15 light, 15 medium." not in axis
            or "Bardia (C4321): Trivoli Regt (T; LTC; Det: II(M) and IX(L))" not in axis
            or len(ltc) < 11 or "Regt HQ Trvli " not in ltc[9]
            or ltc[10] != "b IX(L) Tank Bn IX(L) k 9x CV33 D"):
        raise ValueError("recheck IX(L) deployment, assignment and TOE against §60.31 and p149")

    def checked_rows(case):
        return chart_readings.load(root=ROOT, case=case, verify_source=False)[1][case]["rows"]

    oa = checked_rows("4.44b Pescatori")
    maxima = {r[1]: r[9].splitlines()[-1].strip("()") for r in checked_rows("4.46b C3920")}
    names = {}
    for front, cells in zip(division["paired"] + [tank], oa, strict=True):
        note, unit, label, code, toe, arrives = cells
        if (label, code, arrives) != (front["designation"], front["code"], "D"):
            raise ValueError(f"recheck Pescatori row {front['row']}")
        source = "60.31+p148-r" + front["row"]
        if front is tank:
            # Blank on Pescatori. Its separate p149 entry supplies both values.
            if (note, code, toe) != ("a", "", ""):
                raise ValueError("recheck IX(L) attachment")
            name, code, toe = label, "k", "9 x CV33"
            parent, host = "Trvli/LTC", names[front["attached_to"]]
            source += "+p149-L11+catalog"
        else:
            name = unit.strip()
            parent = host = names[front["assigned_to"]] if front["assigned_to"] else "-"
            source += "+s02-libyan"
        names[front["id"]] = name
        # N means maximum. Each listed weapon point is counted once, including
        # the two different guns in the single artillery regiment.
        strength = maxima[code] if toe == "N" else str(sum(
            int(item.split()[0]) for item in toe.split(", ")))
        if strength != maxima[code]:
            raise ValueError(f"recheck deployed TOE for {label}")
        yield dict(name=name, label=label, location=division["setup_hex"], faction="Italian",
                   source=source + ("+p170" if code == "jj" else "+p169"), arrives=arrives,
                   formation=parent, host=host, toe=toe, code=code, deployed_toe=strength,
                   front=front["id"], paired=front is not tank)


def build():
    text = (ROOT / "data/rules/scenarios.txt").read_text()
    axis = text.split("[60.31]")[1].split("[60.32]")[0]
    allied = text.split("[60.41]")[1].split("[60.42]")[0]
    counters = list(map(json.loads, (ROOT / september_formations.COUNTERS).read_text().splitlines()))
    formations = september_formations.validate(
        ROOT / september_formations.BASE, ROOT / september_formations.COUNTERS)["formations"]
    fronts = defaultdict(list)
    for piece in counters:
        if (piece["kind"] == "Ground unit" and piece["back"] is None
                and piece["confidence"]["side"] == "high"):
            side = {"Axis": "Axis", "Allies": "Commonwealth"}[piece["side"]]
            fronts[side, piece["faction"], piece["front"]["label"]].append(piece["id"])

    with (ROOT / "data/locations.csv").open() as stream:
        places = {r["place"]: r["hexes"].replace(" ", ",") for r in csv.DictReader(stream)}
    if places["Benghazi"] != "A4827" or "Benghazi (B4827)" not in axis:
        raise ValueError("revisit Benghazi conflict with OA p155")
    # Record only a physical-front match. The p46 §5A corrected 2NZ Cv
    # symbol and the printed mark remain distinct in the semantic catalog.
    rows = [HEADER]
    trucks = [["side", "location", "light", "medium", "heavy", "source"]]
    seen = set()
    matched = {}

    def add(name, label, location, faction, source, arrives="D", formation="-", host="-", toe="-",
            *, front=None, paired=False, code="-", deployed_toe="-"):
        side = "Axis" if faction.startswith("Italian") else "Commonwealth"
        ids = sorted(fronts[side, faction, label])
        if front is not None:
            if front not in ids or (not paired and ids != [front]):
                raise ValueError(f"recheck catalog front: {name} {front}")
            ids = [front]
        if name in seen or (label != "-" and not ids):
            raise ValueError(f"duplicate record or missing front: {name} {label}")
        seen.add(name)
        if len(ids) == 1:
            if ids[0] in matched:
                raise ValueError(f"front already used: {name}")
            matched[ids[0]] = (side, faction, label, arrives, location, toe)
        rows.append([name, side, faction, label, ",".join(ids) or "-", arrives,
                     location, formation, host, toe, source, code, deployed_toe])

    # The September tables supply identities even for same-label rows. The
    # row key, not a guessed physical front, distinguishes those units.
    for div, location in [("61", "-"), ("62", "C3918"), ("63", "C4120")]:
        for key, r in formations[div]["rows"].items():
            if sorted(fronts["Axis", "Italian", r["abbreviation"]]) != r["candidate_ids"]:
                raise ValueError(key)
            tank = r["note"] == "a"
            add(r["unit"], r["abbreviation"], location, "Italian",
                key + ("+p149" if tank else "+p145" if div == "61" else "+60.31"),
                r["arrives"], "Aresca/LTC" if tank else div,
                formations[div]["rows"][f"sep1979-{div}-01"]["unit"] if tank else "-",
                r["local_oa"]["toe"] if tank else r["toe"])

    def group(where, location, entries, *, cw=False, page=""):
        section, side, case = ((allied, "Commonwealth", "60.41") if cw
                               else (axis, "Axis", "60.31"))
        start = where + ": "
        line = section.split(start, 1)[1].split("\n\n", 1)[0]
        if line.endswith("Trucks:"):
            line += " " + section.split(start, 1)[1].split("\n\n")[1]
        for name, label, *args in entries:
            if name not in line:
                raise ValueError(f"{case} {where} missing {name}")
            # One deployment hex may draw units from different OA pages.
            faction, formation, host, toe, unit_page = (args + [None] * 5)[:5]
            add(name, label, location, faction or ("British" if cw else "Italian"),
                case + (unit_page or page), formation=formation or "-", host=host or "-", toe=toe or "-")
        if "Trucks:" in line:
            amounts = {kind.lower(): n for n, kind in re.findall(
                r"(\d+) (light|medium|heavy)", line.split("Trucks:")[1], re.I)}
            if not amounts:
                raise ValueError(where)
            trucks.append([side, location, *(amounts.get(k, "0") for k in
                                           ("light", "medium", "heavy")), case])

    black = "Italian Blackshirt"
    group("C4218", "C4218", [("1 CCNN Div", "1 CCNN", black),
                              ("I(M)", "I(M)", None, "Aresca/LTC", "1 CCNN Div")])
    group("C4120", "C4120", [])
    group("C4020", "C4020", [("1 Libyan Div", "1 Libyan")])
    group("C3920", "C3920", [])
    for component in pescatori(axis, (ROOT / "data/charts/text/149.txt").read_text()):
        add(**component)
    group("C3919", "C3919", [("Aresca Regt", "Aresca", None, "LTC")])
    group("C3918", "C3918", [])
    group("C3617", "C3617", [("Maletti Div", "Maletti"),
                              ("II(M)", "II(M)", None, "Trvli/LTC", "Maletti Div")])
    group("C4707", "C4707", [("64 Catanzaro Div", "64 Cat")])
    group("C4507", "C4507", [("4 CCNN Div", "4 CCNN", black)])
    group("Bardia (C4321)", "C4321", [("Trivoli Regt", "Trvli", None, "LTC"),
                                      ("Bardia Garrison", "-")])
    group("Tobruk (C4807)", "C4807", [("Libyan Tank Command", "LTC"), ("Tobruk Garrison", "-")])
    group("Benghazi (B4827)", "B4827?A4827", [("Benghazi Garrison", "-")], page="+p155")
    group("Barce (B5504)", "B5504", [("Libyan Parachute Regt", "1 LibPar")])
    group("Derna (B5925)", "B5925", [("Derna Garrison", "-")])
    for place, address, name, label in [
        ("Mechili", "B4921", "Mechili", "Mechili"), ("Giaribub", "C1014", "Giaribub", "Grbub"),
        ("Bir Scheferzen", "C3419", "Scheferzen", "Scfzm"),
        ("Fort Maddelena", "C3019", "Fort Maddelena", "FtMad"),
        ("el Grein", "C1715", "el Grein", "EGUG"), ("Benina", "A4829", "Benina", "Benina"),
    ]:
        group(f"{place} ({address})", address, [(name + " Garrison", label)], page="+p157")
    group("Soluch (A4130)", "A4130", [("Soluch Garrison", "Soluch"), ("X Cp", "X Cp")])
    # Do not spawn duplicate XXI Cp or 4/1AR from the garbled Libya line.
    group("Anywhere in Libya", "Libya", [(x, x.replace(" ", "")) for x in
          ("1/1AR", "2/1AR", "3/1AR", "4/1AR", "XXI Cp", "XXVI Cp")], page="+sep1979-111")
    group("Within 3 Hexes of C0716", "C0716+3", [("Saharan Det", "Sahara")])
    group("Anywhere on Map A or B", "A/B", [(x, x) for x in (
        "XVIIILib", "XXXIILib", "147", "131", "2/24", "5/1", "6 GaF", "16 GaF",
        "22 GaF", "42 GaF", "350 GaF")], page="+p158+p159")
    group("Tripoli", "Tripoli", [("2 CCNN Div", "2 CCNN", black),
                                 ("XXII Cp", "XXIICp"), ("XXIII Cp", "XXIIICp")])
    # OA p160 note a explicitly denies a 3 CCNN divisional HQ.
    oa = " ".join((ROOT / "data/charts/text/160.txt").read_text().split())
    if "3 CCNN Div" not in axis or "no divisional headquarters" not in oa:
        raise ValueError("review 3 CCNN organization")
    for name, label, formation, toe in [
        ("250th Legion HQ", "250Lgn", "-", "N"),
        ("81st Infantry Bn", "81", "250Lgn", "N"),
        ("156th Infantry Bn", "156", "250Lgn", "N"),
        ("158th Infantry Bn", "158", "250Lgn", "N"),
        ("203rd Machinegun Bn", "203", "-", "N"),
        ("214th Artillery Regt", "214", "-", "6 x 75/18 Gun-Howitzer, 3 x 100/17 Howitzer"),
        ("203rd Engineer Bn", "203", "-", "N"),
    ]:
        if name not in oa:
            raise ValueError(name)
        add(name, label, "Tripoli", black, "60.31+p160", formation=formation, toe=toe)
    group("Tripolitania", "Tripolitania", [("4/10 Army", "4/10Army")])

    def british(address, *entries, page=""):
        group(address, address, entries, cw=True, page=page)

    british("C4131", ("2nd Scots Guards", "2SctGds"),
            ("31st Field Arty Regt", "31 Fld", "Indian", "4 In", None, "6 x 18-pounder"), page="+p126")
    british("C3926", ("1st Coy French Motor Marines", "1FMtMr", "Allied"), page="+p132")
    british("C3922", ("3rd Coldstream Gds", "3CldGds"),
            ("1st Kings Royal Rifle Corps", "1 KRRC", None, "7Spt/7", None, "N"),
            ("4th RHA", "4 RHA", None, "7Spt/7", None, "6 x 18/25-pounders"),
            ("7th Medium Arty Regt", "7 Med"), page="+p117")
    british("C3721", ("1st Royal Northumberland Fusiliers", "1 RNF", None, None, None, "N", "+p122"),
            ("3rd RHA", "3 RHA", None, "7Spt/7", None, "6 x 2-pounders", "+p117"))
    british("C3520", ("1st RTR", "1 RTR", None, "7/7", None, "7 x A9"), page="+p117")
    british("C3320", ("2nd Rifle Bde", "2RflBde", None, "7Spt/7", None, "N"), page="+p117")
    british("C3020", ("11th Hus", "11 Hus", None, "7Spt/7"), page="+p117")
    british("D3714", ("Matruh Garrison", "Selby"),
            ("1 Essex", "1 Essex", None, "23/70", "Matruh Garrison"),
            ("1st Durham Lt Inf", "1 DurLt", None, "23/70", "Matruh Garrison"),
            ("1st South Stafforshires", "1SoStff", None, None, "Matruh Garrison"), page="+p121")
    for name, label in matruh_assignments(
            json.loads((ROOT / "data/external/sep1979-crosswalk.json").read_text()),
            (ROOT / "data/charts/text/121.txt").read_text(),
            (ROOT / "data/charts/text/122.txt").read_text()):
        add(name, label, "D3714", "British", "60.41+p121+p122+sep1979-010",
            formation="Matruh Garrison", toe="N")
    british("D3612", ("7th Armored Division", "7", None, None, None, "1 x Mark VI Light"), page="+p117")
    for name, label, formation, toe in [
        ("4th Armored Bde HQ", "4", "7", "1 x Mark VI Light"),
        ("6th Royal Tank Regt", "6 RTR", "4/7", "10 x Mark VI Lights"),
        ("7th Queens Own Hussars", "7 Hus", "4/7", "10 x Mark VI Lights"),
        ("7th Armored Bde HQ", "7", "7", "1 x A9"),
        ("8th Hussars", "8 Hus", "7/7", "-"), ("7th Support Group HQ", "7 Spt", "7", "N"),
    ]:
        add(name, label, "D3612", "British", "60.41+p117", formation=formation, toe=toe)
    british("D3615", ("4th Indian Division", "4 In", "Indian"))
    british("E1829", ("16th Inf Bde", "16", None, "70"))
    group("Alexandria (E3613 &/or 3714)", places["Alexandria"], [
        (x, y, "New Zealand", "2 NZ" if y != "2 NZ" else "-") for x, y in [
        ("2nd New Zealand Division", "2 NZ"), ("4th NZ Bde", "4 NZ"), ("27th NZ MG Bn", "27 NZ"),
        ("2nd NZ Cavalry", "2NZ Cv"), ("4th NZ FIeld Arty Regt", "4NZ Fld")]], cw=True)
    group("Cairo and/or Helwan (E 1430)", places["Cairo"] + "," + places["Helwan"],
          [("6th Australian Division", "6 Aus", "Australian")], cw=True)
    group("Cairo", places["Cairo"], [("8th Field Arty Regt", "8 Fld"), ("1st Welch", "1 Wich", "Indian"),
          ("1st Cheshire MG Bn", "1 Ches"), ("2nd King’s Own Ryl Regt", "2 KOR")], cw=True, page="+p127")
    group("Anywhere on Map D or E", "D/E", [("8th Medium Arty Regt", "8 Med"),
          ("65th Anti-tank Regt", "65"), ("149th Anti-Tank Regt", "149"), ("9th Heavy AA", "9 HAA"),
          ("15th Light AA", "15 LAA"), ("57th Light AA", "57 LAA")], cw=True)

    # §4.43a is GT/OpS. Transpose to OA §4.45 OpS/GT, including GT1 OpS3.
    track = (ROOT / "data/charts/text/114.txt").read_text().splitlines()
    for line, fragment, name, label, faction, formation in [
        (5, "Polish Bde", "Polish Bde", "Polish", "Allied", "-"),
        (6, "2RTR", "2 RTR", "2 RTR", "British", "-"),
        (6, "7 RTR", "7 RTR", "7 RTR", "British", "-"),
        (6, "6th NZ Fld Arty", "6th NZ Field Arty Regt", "6NZ Fld", "New Zealand", "2 NZ"),
        (8, "1 Fid Arty", "1st Field Arty Regt", "1 Fld", "Indian", "4 In"),
        (9, "3rd Hussars", "3rd Hussars", "3 Hus", "British", "7"),
        (10, "7 in Bde", "7th Indian Bde", "7 In", "Indian", "4 In"),
        (11, "6NZ Bde", "6th NZ Bde", "6 NZ", "New Zealand", "2 NZ"),
        (12, "2/2 Aus", "2/2 Aus Field Arty", "2/2AFld", "Australian", "6 Aus"),
        (13, "11th Czech", "11th Czech Bn", "11 Czch", "Allied", "-"),
        (14, "19 Aus Bde", "19 Aus Bde", "19Aus", "Australian", "6 Aus"),
        (17, "2/1 Aus", "2/1 Aus Field Arty", "2/1AFld", "Australian", "6 Aus"),
    ]:
        turn, stage, *description = track[line - 1].split()
        if fragment not in " ".join(description):
            raise ValueError(f"recheck p114 line {line}")
        add(name, label, "-", faction, f"p114-L{line}", f"{stage}/{turn}", formation)
    for front, side, faction, label, arrives, location, _, _, _, toe, _ in export_roster.records(
            counters, formations, text):
        if matched.get(front) != (side, faction, label, arrives, location, toe):
            raise ValueError(f"lost existing candidate {front}")
    return {"setup.tsv": table(rows), "setup-trucks.tsv": table(trucks)}


if __name__ == "__main__":
    for filename, contents in build().items():
        (FIXTURES / filename).write_text(contents)
