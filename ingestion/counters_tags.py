"""Reviewed sheet ranges and visible designations. Coordinates are one based."""

from functools import cache
from pathlib import Path
from string import ascii_uppercase


@cache
def ground_labels():
    result = {}
    source = Path(__file__).resolve().parents[1] / "data/counters/designations.txt"
    for line in source.read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        section, row, first, *tokens = line.split()
        for col, label in enumerate(tokens, int(first)):
            key = (int(section), int(row), col)
            if key in result or col > 20:
                raise ValueError(f"Duplicate or invalid designation at {key}")
            result[key] = label.replace("_", " ")
    return result


def faction_for(s, r, c):
    if s < 3:
        return "Italian"
    if s == 3:
        if r <= 4:
            return "Italian" if c <= 4 else "Neutral"
        if r <= 8:
            return (
                "Italian"
                if c <= 6
                else "Neutral"
                if r == 5 and c > 18
                else "Italian Blackshirt"
            )
        return "Italian" if c <= 10 else "German"
    if s == 4:
        return "German"
    if s == 5:
        if c <= 10:
            return "Axis" if r <= 9 else "German"
        if r <= 4:
            return "Neutral"
        if (c <= 13 and r <= 8) or (r == 9 and c <= 17) or (r == 10 and c <= 14):
            return "New Zealand"
        if (r == 9 and c in (18, 19)) or r == 10:
            return "Commonwealth"
        return "Allied"
    if s == 6:
        return "Commonwealth"
    if s == 7:
        return "British"
    if s == 8:
        if r <= 2 and c >= 8:
            return "British"
        if 3 <= r <= 6 and c > 10 or r == 7 and 16 <= c <= 18:
            return "South African"
        if (r <= 6 or c <= 6 or c >= 19) and r <= 8:
            return "Indian"
        if r == 9 and c <= 6 or r == 10 and c <= 10:
            return "Commonwealth"
        return "Australian"
    if c <= (10 if r <= 4 else 6 if r <= 8 else 4):
        return "Axis"
    return "Allies" if c <= (10 if r <= 4 else 11 if r <= 6 else 12) else "Neutral"


def metadata(s, r, c):
    faction = faction_for(s, r, c)
    side = (
        "Neutral"
        if faction == "Neutral"
        else "Axis"
        if faction in ("Axis", "Italian", "Italian Blackshirt", "German")
        else "Allies"
    )
    kind, label = designation(s, r, c)
    tags = {"side": side, "faction": faction, "kind": kind, "label": label}
    if evidence := face_evidence(s, r, c, kind, label):
        tags["face_evidence"] = evidence
    return tags


def designation(s, r, c):
    i = (r - 1) * 10 + (c - 1) % 10
    if (
        s == 2
        and c > 10
        and i >= 73
        or s == 3
        and c <= 10
        and (c <= 4 and i < 32 or c >= 7 and i >= 86)
    ):
        numbers = [
            14,
            11,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            96,
            5,
            35,
            20,
            83,
            73,
            84,
            79,
            81,
            85,
            90,
            91,
            87,
            115,
            95,
            151,
            160,
        ]
        if s == 2 and (i == 73 or i == 74 or i >= 83):
            return "SGSU", f"SGSU {numbers[i - 73]}"
        if s == 3:
            number = {
                0: 174,
                1: 176,
                2: 209,
                3: 222,
                10: 258,
                11: 261,
                12: 278,
                13: 236,
                20: 358,
                21: 363,
                22: 368,
                23: 374,
                30: 384,
                31: 604,
                86: 377,
                87: 353,
                88: 193,
                89: 88,
                96: 70,
                97: 75,
                98: "2nd",
                99: 210,
            }[i]
            return "SGSU", f"SGSU {number}"
    if s == 3:
        if c <= 10:
            if r <= 2:
                return "Marker", {
                    4: "Game Turn",
                    5: "Op Stage",
                    6: "Game Turn",
                    7: "Op Stage",
                    8: "A",
                    9: "B",
                    19: "Initiative",
                }.get(i, "Pick and shovel")
            if r <= 4 and c > 4:
                return "Marker", "Sun 0" if i >= 38 else "Crosshair"
            if c <= 6 and r <= 8:
                return "Aircraft", (
                    "Fighter biplane"
                    if r <= 5
                    else "Fighter monoplane"
                    if r == 6 or r == 7 and c <= 2
                    else "Flying boat"
                    if r == 8 and c >= 5
                    else "Bomber"
                )
            if r == 9:
                return "Replacement", (
                    "Tank " + ascii_uppercase[c - 1]
                    if c <= 4
                    else "Gun replacement " + ascii_uppercase[c - 5]
                )
            if r == 10:
                return (
                    ("Ship", "San Giorgio")
                    if c == 6
                    else ("Replacement", "Inf replacement " + ascii_uppercase[c - 1])
                )
        elif r <= 4 or r == 5 and c >= 19:
            if r <= 2:
                return "Marker", "Track"
            if c == 18 and r == 4:
                return "Marker", "Sun and waves"
            letter = i - 20 if i < 37 else i - 21 if r == 4 else c
            return "Marker", "1 " + ascii_uppercase[letter]
        elif r >= 9:
            return (
                "Aircraft",
                "Fighter"
                if r == 9
                else "Dive bomber"
                if c <= 14
                else "Bomber"
                if c <= 19
                else "Flying boat",
            )
    if s == 4 and c > 10:
        if i < 2:
            return "Aircraft", "Transport"
        if i < 4:
            return "Vehicle", ["DSKA", "Tank recovery"][i - 2]
        if i < 12:
            return "Replacement", (
                "Tank " + ascii_uppercase[i - 4]
                if i < 8
                else "Inf replacement " + ascii_uppercase[i - 8]
            )
        if i < 50:
            units = (
                "2/I_St.G.1 1/I_St.G.1 1/I_JG27 4/II_JG27 5/II_JG27 6/II_JG27 7/III_JG27 8/III_JG27 "
                "9/III_JG27 7/III_JG53 8/III_JG53 9/III_JG53 1/I_JG77 1/III_JG77 8/III_JG26 9/III_JG26 1/I_NJG2 8/III_ZG26 "
                "5/II_NJG2 2.(H)_14 4.(H)_12 1(F)_121 6/II_St.G.2 3/I_St.G.1 Stab_St.G.3 1/I_St.G.3 4/II_St.G.3 9/III_St.G.3 "
                "1/I_SG2 7/III_ZG1 5/II_KLG1 7/III_KLG1 7_KLG26 4/II_KG100 1/I_KG54 Stab_KLG1 3/I_KLG1 8/III_KLG77"
            )
            return "SGSU", "SGSU " + units.split()[i - 12].replace("_", " ")
    if s == 5 and c <= 10:
        if i < 24:
            return "Marker", f"Half circle {i + 1}"
        if i < 29:
            return "Vehicle", "Tracked vehicle " + ascii_uppercase[i - 24]
        if i in (29, 63, 86, 87):
            return "Ship", {
                29: "1000 ton A",
                63: "2000 ton D",
                86: "1000 ton B",
                87: "1000 ton C",
            }[i]
        if i < 63:
            return "Vehicle", f"Truck {i - 29}"
        if i < 86:
            return "Vehicle", f"Vehicle {i - 63}"
        if i < 90:
            return "Facility", "Temp repair facility"
        if i < 98:
            return "Aircraft", "Fighter" if i < 96 else "Dive bomber"
        return "Replacement", "Gun replacement " + ascii_uppercase[i - 98]
    if s == 5 and c > 10:
        if i < 4:
            return "Marker", [
                "Short of Stores/Water",
                "Short of Stores/Water",
                "Sun and waves",
                "Railhead",
            ][i]
        if i < 40:
            n = i - 8 if i >= 8 else i + 28
            return "Marker", ("3 " if i < 8 else "6 ") + ascii_uppercase[n % 26] * (
                1 + n // 26
            )
        if i in (87, 88, 94):
            return "Replacement", "Tank " + {87: "A", 88: "B", 94: "C"}[i]
        if i >= 95:
            return "Vehicle", "Tracked vehicle " + ascii_uppercase[i - 95]
    if s == 6:
        if c <= 10 and i < 50:
            return (
                "Aircraft",
                "Fighter"
                if i < 25
                else "Bomber"
                if i < 44
                else "Flying boat"
                if i < 46
                else "Transport",
            )
        if c <= 10 or i < 3:
            units = (
                "11RAF 14RAF 30RAF 33RAF 37RAF 38RAF 39RAF 45RAF 55RAF 73RAF "
                "80RAF 84RAF 94RAF 112RAF 113RAF 127RAF 148RAF 203RAF 208RAF 211RAF "
                "213RAF 216RAF 227RAF 228RAF 229RAF 230RAF 237RAF 260RAF 274RAF 344RAF "
                "450RAF 805FAA 826FAA 889FAA 3RAAF 5RAAF 22RAAF 451RAAF 1SAAF 4SAAF "
                "7SAAF 12SAAF 15SAAF 40SAAF 60SAAF 66USAF 82USAF 451USAF 2Alsace 6_ACS 417RCAF 335_Grk 250RAF"
            )
            return "SGSU", "SGSU " + units.split()[
                i - 50 if c <= 10 else i + 50
            ].replace("_", " ")
        if i < 5:
            return "Vehicle", f"LRDG {i - 2}"
        if i < 11:
            return "Replacement", "Inf replacement " + ascii_uppercase[i - 5]
        if i in (11, 74):
            return "Replacement", "Tank " + ("D" if i == 11 else "E")
        if i < 16:
            return "Replacement", "Gun replacement " + ascii_uppercase[i - 12]
        if i <= 50:
            return "Vehicle", f"Truck {i - 15}"
        if i in (51, 75):
            return "Marker", "Half circle " + ("9" if i == 51 else "8")
        if i < 74:
            return "Vehicle", f"Vehicle {i - 51}"
        if i < 78:
            return "Facility", "Temp repair facility"
        if i < 81:
            return "Vehicle", "TNKDEL " + ascii_uppercase[i - 78]
        ships = (
            "QnElizabeth Valiant Barham York Fiji Arethusa Ajax Euryalus Dido Naiad Marne Bedouin "
            "Partridge Ledbury Lance Jervis Mohawk Nubian Airedale"
        )
        return "Ship", ships.split()[i - 81]
    if s == 8 and (r == 9 and c <= 6 or r == 10 and c <= 10):
        return (
            "Marker",
            f"Half circle {c + 12 if r == 9 else [7, 10, 1, 2, 3, 4, 5, 6, 11, 12][c - 1]}",
        )
    if s == 9:
        if c <= 10:
            if i in (20, 30) or 40 <= i <= 45 or 50 <= i <= 53:
                return "Prison guard", "Prison guard " + str(
                    [20, 30, *range(40, 46), *range(50, 54)].index(i) + 1
                )
            if i in [54, 55, 60, 61, 62, 63]:
                return "Prison camp", "Prison camp " + str(
                    [54, 55, 60, 61, 62, 63].index(i) + 1
                )
            if i in (64, 65) or 70 <= i <= 75 or 80 <= i <= 83 or 90 <= i <= 93:
                return "POW", "POW " + str(
                    [64, 65, *range(70, 76), *range(80, 84), *range(90, 94)].index(i)
                    + 1
                )
            return "Marker", "Dashed circle"
        if i < 10:
            return "Marker", "Eng"
        if i < 25:
            return "Marker", "Depl"
        if i < 30:
            return "Marker", "Blocked harbor"
        if i < 38:
            return "Marker", "Pick and shovel"
        if i < 40:
            return "Marker", "Repair facility damaged"
        if i in (49, 59, 69):
            return "Weather", "Rain"
        if c == 11 or r >= 7 and c == 12:
            return "Marker", "Dashed circle"
        if i < 49:
            return "Marker", "Pinned"
        if i < 59:
            return "Marker", "Destroyed Pipeline"
        if i < 68:
            return "Marker", "Reserve 1"
        return "Marker", "Sun 1"
    return "Ground unit", ground_labels()[s, r, c]


def reverse_label(r, c, front):
    if c <= 10:
        if front != "Dashed circle":
            return front
        return "Blank" if r == 4 else "Solid circle"
    if r == 1:
        return "Contact"
    if r == 2 or r == 3 and c <= 15:
        return "Tap and skull"
    if r == 3:
        return "Destroyed Railroad"
    if r == 4:
        return "Destroyed Road"
    if front == "Dashed circle":
        return "Solid circle" if r == 5 else "Blank"
    if c == 20 and r <= 7:
        return "Sand storm"
    if r == 5:
        return "Road ends"
    if r == 6:
        return "Off road" if c <= 15 else "In training"
    if r == 7 and c <= 18:
        return "Reserve 2"
    if r == 7 or r == 8 and c >= 17:
        return "Sun 0"
    return "Sun 2"


# Counter Section amendments, supplied rulebook p. 46. The printed marks
# remain evidence even when a correction changes the unit's interpretation.
UNIT_ERRATA = {
    (2, 1, 13): ("2A", "No HQ stripe (Bardia)", "Add HQ stripe"),
    (4, 9, 17): ("4B", "AA", "Heavy AA"),
    (5, 9, 12): ("5A", "Tank", "Armored Recon"),
    (8, 6, 3): ("8A", "18 In X", "– (attached to 18th Indian Brigade, not assigned)"),
}


def face_evidence(s, r, c, kind, label):
    """Additional readings by physical face, separate from sheet-level tags."""
    if (s, r, c) in UNIT_ERRATA:
        section, printed, corrected = UNIT_ERRATA[s, r, c]
        return {"front": {"printed_mark": printed, "amendment": {
            "page": 46, "section": section, "corrected_mark": corrected,
        }}}
    if (s, r, c) == (3, 10, 9):
        return {"front": {"archive_label": "SGSU 2", "printed_text": "SGSU 2nd 20",
                          "allowance": "20", "rule": "4.21"}}
    if s == 3 and r <= 2 and c >= 11:
        return {"front": {"status": "provisional", "candidate": "Pipeline", "rule": "52.25"}}
    if s != 9:
        return {}
    commonwealth = {"printed_legend": "ALLIES", "side": "Commonwealth",
                    "amendment": {"page": 46, "section": "9A"}}
    if kind in ("POW", "Prison guard", "Prison camp"):
        text = label.upper()
        return {"front": {"printed_legend": "AXIS", "side": "Axis", "printed_text": text},
                "back": {**commonwealth, "printed_text": text}}
    if label == "Dashed circle" and faction_for(s, r, c) == "Allies":
        back = "Dummy Minefield" if reverse_label(r, c, label) == "Blank" else "Real Minefield"
        return {"front": {**commonwealth, "caption": "Minefield (status unknown)"},
                "back": {**commonwealth, "caption": back}}
    if label == "Depl":
        return {"front": {"printed_text": "Depl"}, "back": {"status": "provisional"}}
    if label == "Destroyed Pipeline":
        return {"front": {"archive_label": "Damaged track", "rule": "4.24"},
                "back": {"printed_text": "Off Road" if c <= 15 else "In Training"}}
    if r == 3 and c >= 16:
        return {"front": {"printed_text": "BLOCKED HARBOR"},
                "back": {"archive_label": "Damaged railway", "rule": "4.24"}}
    if r == 4 and c >= 11:
        front = ({"printed_text": "Repair Facility Damagd"} if c >= 19
                 else {"caption": "Construction Underway"})
        return {"front": front, "back": {"archive_label": "Damaged road", "rule": "4.24"}}
    return {}
