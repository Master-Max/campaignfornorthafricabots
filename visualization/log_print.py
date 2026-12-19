"""Native SVG typography and ruled geometry for the paper log sheets."""

from xml.etree import ElementTree as ET

import pymupdf

from .fonts import font_css

SERIF = "Tinos, 'Times New Roman', 'Liberation Serif', serif"
SANS = "Arimo, Arial, 'Liberation Sans', sans-serif"
DISPLAY = "Jost, 'Arial Black', 'DejaVu Sans', sans-serif"
GAME = "THE CAMPAIGN FOR NORTH AFRICA"
RIGHTS = "Copyright  ©  1979, Simulations Publications, Inc., New York, N.Y., 10010"
COPY = "SPI grants permission to photocopy this sheet in limited quantities for personal use only."


def num(value):
    return f"{value:.3f}".rstrip("0").rstrip(".")


class Paper:
    """Rules share the field catalog's coordinates to prevent drifting rows."""

    def __init__(self, svg, form):
        self.form = form
        self.fields = {f["id"]: f["box"] for f in form["fields"]}
        self.layer = ET.SubElement(svg, "g", id="print", fill="#151515")
        self.rules = ET.SubElement(
            self.layer, "g", id="rules", stroke="#191919", fill="none"
        )
        self.type = ET.SubElement(self.layer, "g", id="labels")

    def line(self, x, y, x2, y2, weight=1, **attr):
        return ET.SubElement(
            self.rules,
            "line",
            x1=num(x),
            y1=num(y),
            x2=num(x2),
            y2=num(y2),
            **{"stroke-width": num(weight)},
            **attr,
        )

    def box(self, x, y, w, h, weight=1):
        ET.SubElement(
            self.rules,
            "rect",
            x=num(x),
            y=num(y),
            width=num(w),
            height=num(h),
            **{"stroke-width": num(weight)},
        )

    def text(
        self,
        x,
        y,
        value,
        size=12,
        *,
        face=SERIF,
        bold=True,
        anchor="middle",
        limit=None,
        length=None,
        **attrs,
    ):
        # Standard PDF font widths give a conservative fallback fit on narrow headings.
        if limit:
            metric = (
                ("tibo" if bold else "tiro")
                if face == SERIF
                else ("hebo" if bold else "helv")
            )
            size = min(
                size,
                limit / pymupdf.get_text_length(value, fontname=metric, fontsize=1),
            )
        if length:
            attrs.update(textLength=num(length), lengthAdjust="spacingAndGlyphs")
        label = ET.SubElement(
            self.type,
            "text",
            x=num(x),
            y=num(y),
            **{
                "font-size": num(size),
                "font-weight": "900" if face == DISPLAY else "700" if bold else "400",
                "font-family": face,
                "text-anchor": anchor,
            },
            **attrs,
        )
        label.text = value
        return label

    def stacked(self, x, y, text, size=12, **kwargs):
        parts = text.split("|")
        for i, line in enumerate(parts):
            self.text(x, y + (i + 1 - len(parts)) * size, line, size, **kwargs)

    def logo(self, x, y, w):
        self.text(
            x + w / 2,
            y + w * 0.076,
            "THE CAMPAIGN FOR",
            w * 0.10,
            face=DISPLAY,
            length=w * 0.835,
        )
        self.text(
            x + w / 2, y + w * 0.204, "NORTH AFRICA", w * 0.153, face=DISPLAY, length=w
        )

    def footer(self, left, right, y, size):
        self.text(left, y, COPY, size, bold=False, anchor="start")
        self.text(right, y, RIGHTS, size * 0.88, face=SANS, bold=False, anchor="end")

    def grid(
        self,
        key,
        labels="",
        size=12,
        *,
        heavy=(),
        every=0,
        skip=0,
        outer=1.6,
        thin=0.85,
    ):
        group = next(g for g in self.form["groups"] if g["id"] == key)
        count = group["rows"]
        row = [self.fields[f"{key}.01.{col}"] for col in group["columns"]]
        left, top = row[0][0] - 1.5, row[0][1] - 1.5
        right = row[-1][0] + row[-1][2] + 1.5
        pitch = row[0][3] + 3
        end = round(top + pitch * count)
        self.box(left, top, right - left, end - top, outer)
        for i, (x, _, w, _) in enumerate(row):
            if i:
                self.line(x - 1.5, top, x - 1.5, end, outer if i in heavy else thin)
            if labels and labels[i]:
                self.stacked(x + w / 2, top - 5, labels[i], size, limit=w)
        for i in range(1, count):
            y = top + i * (end - top) / count
            self.line(
                row[skip][0] - 1.5,
                y,
                right,
                y,
                outer if every and not i % every else thin,
            )

    def print_form(self):
        key = self.form["id"]
        if key == "field-commander":
            self.logo(51, 33, 249)
            self.stacked(326, 78, "FIELD COMMANDER|CONTROL SHEET", 27, anchor="start")
            self.box(707, 27, 161, 59, 1.7)
            self.line(761, 27, 761, 86)
            self.line(761, 56, 868, 56, 1.5, **{"stroke-dasharray": "3 2"})
            self.text(731, 41, "Stores", 14)
            self.text(764, 39, "Front Line (approx)", 10, bold=False, anchor="start")
            self.text(764, 69, "Other (approx)", 10, bold=False, anchor="start")
            self.text(674, 96, "Close Assault:", 14)
            self.grid(
                "units",
                [
                    "Units",
                    "CPA",
                    "Capability Points Expended",
                    "Cohesion",
                    "Breakdown|Points",
                    "Offense",
                    "Defense",
                    "Fuel",
                    "Ammo",
                ],
                14,
                heavy=(2, 5, 7),
            )
            self.grid("remarks", outer=1.6)
            self.footer(54, 868, 648, 9.5)
        elif key == "pow":
            self.text(50, 63, "POW CONTROL SHEET", 28, anchor="start")
            self.text(563, 56, GAME, 15, face=DISPLAY, length=293)
            self.text(401, 76, "GUARDS", 14)
            self.text(739, 76, "PRISONERS", 14)
            shared = [
                "Nr. Points",
                "CP’s Expended",
                "Unit(s) of Origin",
                "Nr. Points",
                "CP’s Expended",
            ]
            self.grid(
                "camps", ["Hex Nr.", "POW Camp", *shared], 14, heavy=(2, 5), outer=2.4
            )
            self.grid(
                "markers",
                ["Hex Nr.", "Guards|Marker", "Prisoners|Marker", *shared],
                13,
                heavy=(3, 6),
                outer=2.4,
            )
            self.footer(51, 865, 687, 10)
        elif key == "naval-convoy":
            self.logo(51, 50, 268)
            self.text(570, 105, "NAVAL LOG CONVOY SHEET", 27)
            for x, text in [
                (142, "ARRIVES"),
                (287, "SUPPLIES"),
                (681, "REPLACEMENT POINTS"),
            ]:
                self.text(x, 143, text, 14)
            self.grid(
                "convoys",
                [
                    "Convoy|Lane",
                    "Game|Turn",
                    "Op|Stage",
                    "Tonnage",
                    "Ammo",
                    "Fuel",
                    "Stores",
                    "Trucks",
                    "Infantry",
                    "Other",
                ],
                10.5,
                heavy=(1, 3, 4, 7, 8),
            )
            self.footer(52, 868, 674, 9.5)
        elif key == "air-mission":
            self.logo(52, 36, 214)
            self.text(536, 79, "AIR MISSION CONTROL SHEET", 27)
            self.stacked(74, 134, "Target|Hex", 10)
            self.text(143, 134, "Mission Type", 10)
            self.text(531, 133, "BASE OF ORIGIN", 10)
            self.grid("missions", skip=1, thin=1.1)
            self.footer(53, 871, 662, 9.5)
        elif key == "vehicle-repair":
            self.logo(45, 31, 200)
            self.text(620, 61, COPY, 8.8, bold=False, anchor="end")
            self.text(620, 71, RIGHTS, 8.1, bold=False, anchor="end", face=SANS)
            self.text(330, 115, "VEHICLE REPAIR CONTROL SHEET", 26)
            self.line(45, 148, 621, 148)
            self.grid(
                "vehicles",
                ["Vehicle Location", "Vehicle Type", "Nr. of Vehicles", "State"],
                13,
                heavy=(1, 2, 3),
            )
        elif key == "supply-dump":
            self.logo(149, 27, 332)
            self.text(314, 131, "SUPPLY DUMP CONTROL SHEET", 25.5)
            self.text(313, 147, RIGHTS, 8.5, face=SANS, bold=False)
            self.text(313, 160, COPY, 9, bold=False)
            self.grid(
                "dumps",
                [
                    "Hex Nr.",
                    "Supply|Dump Nr.",
                    "Ammo Pts.",
                    "Fuel Pts.",
                    "Stores Pts.",
                    "Water Pts.",
                ],
                13,
                heavy=(2, 3, 4, 5),
            )
        elif key == "truck-control":
            self.trucks()
        elif key == "supply-requisition":
            self.line(14, 0, 404, 0)
            self.text(14, 18, "SUPPLY REQUISITION FORM", 17.5, anchor="start")
            self.grid(
                "requests",
                [
                    "Unit",
                    "“Empty”|Trucks",
                    "Ammo",
                    "Fuel",
                    "Stores",
                    "Water",
                    "Replacement Points",
                ],
                9,
                outer=1.2,
                thin=0.6,
            )
        elif key == "supply-summary":
            self.summary()
        elif key == "squadron":
            self.squadron()
        else:
            self.formation()

    def trucks(self):
        self.logo(33, 25, 224)
        self.stacked(
            474, 55, "TRUCK AND MAJOR END ITEMS|CONTROL SHEET", 18, anchor="start"
        )
        self.grid(
            "trucks",
            ["Hex Nr.", "CP’s Expended", "Truck|Nr."],
            8.5,
            outer=1.25,
            thin=0.65,
            every=1,
        )
        self.grid(
            "cargo",
            [
                "Light",
                "Medium",
                "Heavy",
                *["Trucks with"] * 4,
                "Combat Arms & Prisoners",
            ],
            8.5,
            outer=1.25,
            thin=0.65,
            every=3,
        )
        self.grid(
            "empty", ["Light", "Med", "Heavy"], 8.5, outer=1.25, thin=0.65, every=1
        )
        for x, label in [
            (216, "TOTAL TRUCK PTS."),
            (312, "AMMUNITION"),
            (403, "FUEL"),
            (493, "STORES"),
            (583, "WATER"),
            (826, "EMPTY TRUCKS"),
        ]:
            self.text(x, 92, label, 8.8)
        self.text(34, 562, RIGHTS, 5.5, face=SANS, bold=False, anchor="start")
        self.text(34, 571, COPY, 6, bold=False, anchor="start")
        for x, value in [
            (312, "Light (2), Medium (4), Heavy (8)"),
            (403, "Light (50), Medium (120),|Heavy (250)"),
            (493, "Light (6), Medium (15),|Heavy (30)"),
            (583, "Light (40), Medium (100),|Heavy (200)"),
            (
                706,
                "Infantry: Light (½), Medium (1), Heavy (2)|Guns: Light (na), Medium (1), Heavy (1)",
            ),
        ]:
            self.stacked(
                x,
                556 if "|" not in value else 562,
                value,
                6,
                bold=False,
                limit=87 if x < 600 else 149,
            )

    def summary(self):
        self.logo(14, 23, 151)
        self.text(405, 51, COPY, 5.8, anchor="end", bold=False)
        self.text(405, 58, RIGHTS, 5.4, anchor="end", bold=False, face=SANS)
        self.text(208, 85, "FORCES SUPPLY SUMMARY", 17.5)
        self.text(14, 100, "NEEDED PER OPSTAGE:", 9, anchor="start")
        self.text(171, 100, "Stores (once a week):", 9, anchor="start", limit=75)
        self.line(249, 100, 404, 100, 0.6)
        for y in [120, 140, 160, 179]:
            self.line(14, y, 404, y, 0.6)
        for x, y, t, width in [
            (14, 117, "Total Trucks (Convoy Pts.):", 104),
            (14, 137, "Fuel: Air Force =", 64),
            (14, 157, "Fuel: Combat Units", 73),
            (147, 157, "Max. =", 27),
            (281, 157, "Min. =", 26),
            (14, 177, "Ammo: Combat Units =", 90),
            (209, 177, "Air Force =", 43),
        ]:
            self.text(x, y, t, 9, anchor="start", limit=width)
        self.text(209, 192, "CURRENTLY AVAILABLE:", 9)
        self.text(52, 199, "Dump/Trucks", 9)
        self.text(32, 209, "(page", 9, anchor="start")
        self.text(68, 209, ")", 9, anchor="start")
        self.grid(
            "available",
            ["", "Ammunition", "Fuel", "Stores", "Water"],
            9,
            outer=1.2,
            thin=0.6,
        )

    def squadron(self):
        self.text(325, 21, "SQUADRON GROUND SUPPORT UNIT SHEET", 20)
        for i, group in enumerate(self.form["groups"]):
            key = group["id"]
            x = self.fields[key + ".name"][0] - 29
            y = 0 if i < 3 else 460
            for dx, dy, label in [(0, 35, "SGSU"), (90, 35, "Hex"), (0, 53, "AC Type")]:
                self.text(x + dx, y + dy, label, 10, anchor="start")
            self.line(x, y + 39, x + 182, y + 39, 0.8)
            self.line(x, y + 57, x + 182, y + 57, 0.8)
            self.box(x, y + 62, 182, 405 if i < 3 else 293, 1.6)
            for dx, label in [
                (10, "ID"),
                (41, "Pilot"),
                (82, "Fuel/Ready"),
                (122, "Ammo"),
                (157, "Mission"),
            ]:
                self.text(x + dx, 89 if i < 3 else 537, label, 9.5, bold=False)
            for n in range(1, group["rows"] + 1):
                prefix = f"{key}.{n:02}."
                yy = self.fields[prefix + "pilot"][1]
                self.text(x + 19, yy + 11, str(n), 12, anchor="end")
                for col in ("pilot", "ammo", "mission"):
                    xx, yy, w, h = self.fields[prefix + col]
                    self.line(xx, yy + h, xx + w, yy + h, 0.48)
                for col in ("fuel", "ready"):
                    self.box(*self.fields[prefix + col], 0.5)
        self.text(37, 831, GAME, 11, face=DISPLAY, length=197, anchor="start")
        self.text(610, 831, COPY, 8.8, bold=False, anchor="end", limit=312)
        self.text(
            623,
            812,
            RIGHTS,
            7,
            face=SANS,
            bold=False,
            anchor="start",
            transform="rotate(-90 623 812)",
        )

    def formation(self):
        brigade = self.form["id"] == "brigade"
        infantry = self.form["id"] == "infantry-division"
        if brigade:
            self.text(62, 61, "BRIGADE TOE", 25.5, anchor="start")
            self.text(322, 48, GAME, 11, face=DISPLAY, length=199, anchor="start")
            self.text(322, 61, COPY, 8.6, bold=False, anchor="start", length=313)
            self.text(61, 826, RIGHTS, 8, face=SANS, bold=False, anchor="start")
            self.box(62, 73, 576, 729, 2.7)
            self.line(446, 73, 446, 374, 2.4)
            self.line(62, 374, 638, 374, 2.6)
            self.line(174, 374, 174, 802, 2.4)
            self.line(385, 374, 385, 802, 2.4)
            self.line(174, 548, 385, 548, 2.4)
            self.stacked(74, 407, "Combat|Information", 12.5, anchor="start")
            self.text(285, 396, "1st Line Trucks", 13)
            self.text(186, 568, "Notes", 13, anchor="start")
            for y in [463, 548, 630, 716]:
                self.line(385, y, 638, y, 2)
            supply_center = 511
        else:
            left = 55 if infantry else 37
            right = 886 if infantry else 868
            divider = 666 if infantry else 650
            self.box(left, 51, right - left, 496, 2)
            self.text(left, 21, GAME, 10.8, face=DISPLAY, length=187, anchor="start")
            self.text(left, 38, self.form["title"].upper(), 17.5, anchor="start")
            self.text(
                474 if infantry else 430,
                47,
                "Infantry Division" if infantry else "Division",
                8.5,
                anchor="end",
            )
            self.text(643 if infantry else 627, 47, "Basic Morale", 8.5, anchor="end")
            self.text(left + 78, 74, "Notes", 9)
            self.text(
                432 if infantry else 370,
                74,
                "Maneuver Elements" if infantry else "Maneuver Elements and Support",
                8.7,
            )
            self.text(divider - 47, 74, "Combat Information", 8.6, limit=87)
            self.text(divider + 110, 74, "1st Line Trucks", 9)
            self.line(divider, 51, divider, 547, 2)
            for y in [190, 262, 334, 405, 477]:
                self.line(divider, y, right, y, 1.6)
            supply_center = divider + 110
            self.footer(left, right, 562, 6.2)
            if infantry:
                self.line(211, 51, 211, 143, 1.5)
                self.line(211, 143, 289, 143, 1.5)
                self.line(289, 51, 289, 362, 1.5)
                self.line(55, 362, 574, 362, 1.6)
                self.line(574, 51, 574, 446, 2)
                self.line(381, 446, 666, 446, 1.8)
                self.line(381, 446, 381, 547, 1.6)
                self.text(530, 460, "Augmentation", 9)
                self.text(84, 449, "Support", 9)
                self.infantry_symbols()
            else:
                self.line(192, 51, 192, 156, 1.5)
                self.line(192, 156, 269, 156, 1.5)
                self.line(269, 51, 269, 547, 1.5)
                self.line(37, 350, 269, 350, 1.6)
                self.line(553, 51, 553, 443, 2)
                self.line(553, 443, 650, 443, 2)
                self.text(166, 365, "Augmentation", 9)
            for x, label in [
                (divider + 23, "Gun Points"),
                (divider + 83, "Trucks"),
                (divider + 171, "Infantry Points"),
            ]:
                self.text(x, 492, label, 7, bold=False)

        # Counter slots and printed numerical boxes match the field rectangles.
        for name, (x, y, w, h) in self.fields.items():
            if name not in ("notes", "division", "basic_morale"):
                self.box(x - 1.5, y - 1.5, w + 3, h + 3, 1 if brigade else 0.77)
        for k, caption in [
            ("anti_aircraft", "Anti-|Aircraft"),
            ("barrage", "Barrage"),
            ("anti_armor", "Anti-|Armor"),
            ("offense", "Off|Close|Assault"),
            ("defense", "Def|Close|Assault"),
            ("cohesion", "Cohesion"),
        ]:
            x, y, w, h = self.fields["combat." + k]
            pitch = 10 if brigade else 7
            self.stacked(
                x - 5,
                y + h / 2 + pitch * (0.35 + caption.count("|") / 2),
                caption,
                pitch,
                bold=False,
                anchor="end",
            )
        for kind in ("light", "medium", "heavy"):
            x, y, w, h = self.fields["trucks.total." + kind]
            self.text(
                x + w / 2,
                477 if brigade else 141,
                kind.title(),
                10 if brigade else 7,
                bold=False,
            )
        if not brigade:
            for k in ("total", "empty"):
                x, y, w, h = self.fields["trucks." + k + ".light"]
                self.text(x - 6, y + h / 2 + 2, k.title(), 7, bold=False, anchor="end")
        for name, label in [
            ("ammo", "Ammunition"),
            ("fuel", "Fuel"),
            ("stores", "Stores"),
            ("water", "Water"),
            ("infantry_guns", "Infantry/Guns"),
        ]:
            if name + ".trucks" not in self.fields:
                continue
            y = self.fields[name + ".trucks"][1]
            self.text(
                supply_center, y - (17 if brigade else 9), label, 13 if brigade else 9
            )
            for kind in ("points", "trucks"):
                x, y, w, h = self.fields[name + "." + kind]
                self.text(
                    x + w / 2, y - 5, kind.title(), 10 if brigade else 7, bold=False
                )

    def infantry_symbols(self):
        def symbol(x, y, kind):
            self.box(x, y, 15, 9, 0.9)
            if kind in ("infantry", "recon"):
                self.line(x, y + 9, x + 15, y, 0.9)
            if kind == "infantry":
                self.line(x, y, x + 15, y + 9, 0.9)
            if kind in ("gun", "anti"):
                ET.SubElement(
                    self.rules,
                    "circle",
                    cx=num(x + 7.5),
                    cy=num(y + 4),
                    r="1.45",
                    fill="#191919",
                )
            if kind in ("anti", "aa"):
                a, b = (0, 9) if kind == "anti" else (9, 0)
                self.line(x, y + a, x + 7.5, y + b)
                self.line(x + 7.5, y + b, x + 15, y + a)
            if kind == "engineer":
                self.line(x + 3, y + 2, x + 12, y + 2)
                for dx in (3, 7.5, 12):
                    self.line(x + dx, y + 2, x + dx, y + 7)

        symbol(224, 130, "infantry")
        self.text(231, 129, "XX", 5.7, bold=False)
        for y in (153, 244, 335):
            for i, x in enumerate((326, 389, 453, 517)):
                symbol(x, y, "infantry")
                if i:
                    self.text(x + 7.5, y - 1, "II", 5.5, bold=False)
                    self.text(x - 7, y - 31, "=" if i == 1 else "+", 15, face=SANS)
        for x, kind in zip(
            (125, 190, 252, 316, 382, 446, 511),
            ("anti", "gun", "gun", "gun", "aa", "recon", "engineer"),
            strict=True,
        ):
            symbol(x, 438 if x < 380 else 432, kind)
        symbol(316, 530, "infantry")


def template(form):
    w, h = form["width"], form["height"]
    svg = ET.Element(
        "svg",
        xmlns="http://www.w3.org/2000/svg",
        viewBox=f"0 0 {w} {h}",
        width=str(w),
        height=str(h),
    )
    ET.SubElement(svg, "title").text = form["title"]
    ET.SubElement(svg, "rect", width="100%", height="100%", fill="white")
    ET.SubElement(svg, "style").text = font_css("serif", "sans", "display")
    Paper(svg, form).print_form()
    fields = ET.SubElement(svg, "g", id="fields", fill="none")
    for f in form["fields"]:
        x, y, width, height = map(str, f["box"])
        cell = ET.SubElement(
            fields, "rect", id=f["id"], x=x, y=y, width=width, height=height
        )
        ET.SubElement(cell, "title").text = f["label"]
    return ET.tostring(svg, encoding="unicode")
