"""Calibrated fields on the 13 original paper forms, in SVG viewBox units."""

from dataclasses import asdict, dataclass, field

# Source ID is (PDF page offset from 180, half, panel), read before rotation.
# Box positions were measured on upright reference images of these exact sizes.
SHEETS = [
    ("field-commander", "Field Commander Control Sheet", "103"),
    ("brigade", "Brigade TOE", "110"),
    ("infantry-division", "Infantry Division Logsheet", "001"),
    ("armored-division", "Armored Division Log Sheet", "000"),
    ("vehicle-repair", "Vehicle Repair Control Sheet", "111"),
    ("naval-convoy", "Naval Log Convoy Sheet", "101"),
    ("pow", "POW Control Sheet", "100"),
    ("squadron", "Squadron Ground Support Unit Sheet", "112"),
    ("air-mission", "Air Mission Control Sheet", "102"),
    ("truck-control", "Truck and Major End Items Control Sheet", "010"),
    ("supply-dump", "Supply Dump Control Sheet", "113"),
    ("supply-requisition", "Supply Requisition Form", "011"),
    ("supply-summary", "Forces Supply Summary", "011"),
]


@dataclass
class Form:
    id: str
    title: str
    panel: str
    fields: list = field(default_factory=list)
    groups: list = field(default_factory=list)

    def add(self, key, x, y, w, h, label=None, kind="text"):
        self.fields.append(
            {
                "id": key,
                "label": label or key.replace(".", " · ").replace("_", " ").title(),
                "box": [round(v, 2) for v in (x, y, w, h)],
                "type": kind,
            }
        )

    def table(self, key, columns, edges, y, end, count, *, checks=(), label=None):
        columns = columns.split()
        if len(columns) + 1 != len(edges):
            raise ValueError(key)
        self.groups.append(
            {
                "id": key,
                "label": label or key.replace("_", " ").title(),
                "rows": count,
                "columns": columns,
            }
        )
        height = (end - y) / count
        for row in range(count):
            for col, name in enumerate(columns):
                self.add(
                    f"{key}.{row + 1:02}.{name}",
                    edges[col] + 1.5,
                    y + height * row + 1.5,
                    edges[col + 1] - edges[col] - 3,
                    height - 3,
                    kind="check" if name in checks else "text",
                )

    def slots(self, key, rows, w, h):
        positions = [(x, y) for y, xs in rows for x in xs]
        self.groups.append(
            {
                "id": key,
                "label": key.title(),
                "rows": len(positions),
                "columns": ["unit"],
            }
        )
        for i, (x, y) in enumerate(positions, 1):
            self.add(f"{key}.{i:02}.unit", x, y, w, h)

    def record(self):
        width, height = (
            (900, 577)
            if self.panel[0] == "0"
            else (900, 698)
            if self.panel[1] == "0"
            else (660, 850)
        )
        crop = (0, 0, width, height)
        if self.id == "supply-summary":
            width, height = 420, 362
            crop = (0, 0, width, height)
        if self.id == "supply-requisition":
            width, height = 420, 201
            crop = (0, 364, width, 565)
        return {
            **asdict(self),
            "width": width,
            "height": height,
            "crop": list(crop),
            "page": 180 + int(self.panel[0]),
            "asset": f"assets/logs/{self.id}.svg",
        }


def fill(f):
    if f.id == "field-commander":
        f.add("stores.total", 709, 44, 49, 40)
        f.add("stores.front_line", 763, 41, 102, 13)
        f.add("stores.other", 763, 72, 102, 13)
        f.table(
            "units",
            "unit cpa cp_expended cohesion breakdown_points offense defense fuel ammo",
            [53, 176, 219, 442, 522, 606, 673, 738, 801, 868],
            121,
            575,
            15,
        )
        f.table("remarks", "left center right", [53, 326, 596, 868], 575, 636, 2)
    elif f.id == "vehicle-repair":
        f.table(
            "vehicles",
            "location type count state",
            [45, 196, 350, 465, 621],
            195,
            801,
            21,
        )
    elif f.id == "naval-convoy":
        f.table(
            "convoys",
            "lane game_turn op_stage tonnage ammo fuel stores trucks infantry other",
            [51, 110, 152, 195, 256, 337, 418, 498, 601, 662, 867],
            174,
            658,
            24,
        )
    elif f.id == "pow":
        shared = "guard_points guard_cp origin prisoner_points prisoner_cp"
        f.table(
            "camps",
            "hex camp " + shared,
            [49, 130, 200, 299, 420, 603, 713, 865],
            103,
            264,
            6,
        )
        f.table(
            "markers",
            "hex guard_marker prisoner_marker " + shared,
            [50, 122, 185, 287, 388, 509, 693, 779, 865],
            295,
            669,
            14,
        )
    elif f.id == "air-mission":
        # The target column is a continuous strip. Align one target with each mission line.
        f.table(
            "missions",
            "target_hex mission_type " + " ".join(f"base_{n:02}" for n in range(1, 26)),
            [
                53,
                95,
                194,
                220,
                248,
                275,
                303,
                330,
                355,
                382,
                410,
                436,
                464,
                490,
                517,
                545,
                573,
                600,
                626,
                654,
                680,
                709,
                736,
                761,
                789,
                816,
                844,
                870,
            ],
            142,
            645,
            25,
        )
    elif f.id == "truck-control":
        # Eleven heavy rows each contain three independently writable cargo lines.
        f.table("trucks", "hex cp_expended number", [34, 70, 141, 168], 114, 548, 11)
        f.table(
            "cargo",
            "light medium heavy ammo fuel stores water combat_arms_prisoners",
            [168, 201, 233, 265, 358, 449, 539, 629, 785],
            114,
            548,
            33,
        )
        f.table("empty", "light medium heavy", [785, 812, 837, 864], 114, 548, 11)
    elif f.id == "supply-dump":
        f.table(
            "dumps",
            "hex number ammo fuel stores water",
            [26, 120, 217, 310, 405, 501, 602],
            276,
            739,
            12,
        )
    elif f.id == "supply-requisition":
        f.table(
            "requests",
            "unit empty_trucks ammo fuel stores water replacement_points",
            [14, 91, 130, 168, 207, 246, 284, 404],
            44,
            182,
            7,
        )
    elif f.id == "supply-summary":
        for key, x, y, w in [
            ("stores_weekly", 248, 86, 155),
            ("truck_convoy_points", 120, 106, 283),
            ("air_fuel", 80, 126, 323),
            ("combat_fuel", 89, 146, 56),
            ("maximum_fuel", 175, 146, 103),
            ("minimum_fuel", 308, 146, 95),
            ("combat_ammo", 107, 165, 96),
            ("air_ammo", 254, 165, 149),
        ]:
            f.add("needed." + key, x, y, w, 13)
        f.add("page", 53, 201, 14, 9)
        f.table(
            "available",
            "dump_or_trucks ammo fuel stores water",
            [14, 91, 169, 247, 325, 404],
            212,
            350,
            7,
        )
    elif f.id == "squadron":
        for panel in range(6):
            key = f"sgsu_{panel + 1:02}"
            x = [36, 233, 430][panel % 3]
            y = 0 if panel < 3 else 460
            f.add(key + ".name", x + 29, y + 25, 55, 13)
            f.add(key + ".hex", x + 108, y + 25, 73, 13)
            f.add(key + ".aircraft_type", x + 42, y + 42, 138, 13)
            # The upper and lower blocks carry 24 and 18 preprinted aircraft IDs.
            count = 24 if panel < 3 else 18
            f.groups.append(
                {
                    "id": key,
                    "label": f"SGSU {panel + 1}",
                    "rows": count,
                    "columns": ["pilot", "fuel", "ready", "ammo", "mission"],
                }
            )
            for row in range(count):
                yy = (94 if panel < 3 else 543) + 14.96 * row
                for col, dx, w in [
                    ("pilot", 27, 26),
                    ("fuel", 68, 9),
                    ("ready", 87, 9),
                    ("ammo", 109, 26),
                    ("mission", 147, 26),
                ]:
                    check = col in ("fuel", "ready")
                    f.add(
                        f"{key}.{row + 1:02}.{col}",
                        x + dx,
                        yy if check else yy - 2,
                        w,
                        9 if check else 12,
                        kind="check" if check else "text",
                    )
    else:
        formation(f)


def formation(f):
    brigade = f.id == "brigade"
    infantry = f.id == "infantry-division"
    if brigade:
        f.slots("elements", [(y, [114, 199, 286, 370]) for y in [133, 270]], 62, 65)
        f.slots("support", [(y, [472, 561]) for y in [133, 270]], 65, 65)
        f.add("notes", 178, 575, 201, 221)
        combat = (109, 55, [444, 505, 563, 621, 678, 736])
        trucks = ([203, 265, 329], [413, 491], 43, 43)
        supplies = ([396, 521], [406, 491, 574, 659, 744], 101, 44)
    else:
        f.add("division", 476 if infantry else 433, 31, 95 if infantry else 119, 17)
        f.add("basic_morale", 646 if infantry else 630, 31, 96, 17)
        if infantry:
            f.add("headquarters", 225, 68, 48, 49)
            f.add("notes", 59, 85, 146, 271)
            f.slots(
                "maneuver", [(y, [327, 389, 454, 517]) for y in [91, 183, 273]], 48, 48
            )
            f.slots(
                "support",
                [
                    (376, [126, 191, 253, 317, 383, 446, 512]),
                    (469, [126, 191, 253, 317]),
                ],
                47,
                49,
            )
            f.slots("augmentation", [(469, [408, 473, 537, 603])], 48, 49)
            combat = (611, 48, [129, 182, 235, 288, 339, 392])
            trucks = ([713, 772, 831], [100, 147], 47, 29)
            supplies = ([785, 674], [212, 282, 355, 426], 93, 41)
            extras = [(674, 30), (719, 28), (796, 80)]
            f.add("reserves.trucks_right", 751, 497, 28, 42)
        else:
            f.add("headquarters", 206, 75, 47, 50)
            f.add("notes", 41, 82, 146, 264)
            f.slots(
                "maneuver_support",
                [(y, [294, 358, 423, 488]) for y in [106, 197, 288, 380]]
                + [(471, [294, 358, 423, 488, 552])],
                47,
                49,
            )
            f.slots("augmentation", [(y, [77, 142, 206]) for y in [380, 471]], 48, 49)
            combat = (594, 48, [119, 172, 224, 277, 330, 382])
            trucks = ([681, 746, 810], [95, 147], 47, 35)
            supplies = ([660, 765], [212, 285, 357, 426], 88, 41)
            extras = [(658, 30), (705, 66), (788, 71)]
        for key, (x, w) in zip(
            ("gun_points", "trucks", "infantry_points"), extras, strict=True
        ):
            f.add("reserves." + key, x, 497, w, 42)
    x, w, ys = combat
    for name, y in zip(
        ("anti_aircraft", "barrage", "anti_armor", "offense", "defense", "cohesion"),
        ys,
        strict=True,
    ):
        f.add("combat." + name, x, y, w, 35 if brigade or name != "cohesion" else 34)
    xs, ys, w, h = trucks
    for row, y in enumerate(ys):
        for kind, x in zip(("light", "medium", "heavy"), xs, strict=True):
            f.add("trucks." + ("empty" if row else "total") + "." + kind, x, y, w, h)
    xs, ys, w, h = supplies
    for name, y in zip(
        ("ammo", "fuel", "stores", "water", "infantry_guns"), ys, strict=False
    ):
        for kind, x in zip(("trucks", "points"), xs, strict=True):
            f.add(name + "." + kind, x, y, w, h)


def catalog():
    forms = []
    for args in SHEETS:
        form = Form(*args)
        fill(form)
        forms.append(form.record())
    return {"schema": 1, "forms": forms}
