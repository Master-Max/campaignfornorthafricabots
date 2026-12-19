"""Draw editable symbols and printable sheets of custom counters."""

import math
import re
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field


# Conventional friendly land-unit frames and function indicators.
SYMBOLS = (
    "infantry",
    "armor",
    "mechanized_infantry",
    "artillery",
    "reconnaissance",
    "engineer",
)
ECHELONS = {
    "company": "I",
    "battalion": "II",
    "regiment": "III",
    "brigade": "X",
    "division": "XX",
    "corps": "XXX",
    "army": "XXXX",
}


@dataclass(frozen=True)
class Unit:
    id: str
    symbol: str
    label: str = ""
    echelon: str = ""
    values: dict[str, str | int] = field(default_factory=dict)
    fill: str = "#ffffff"
    source_id: str = ""

    def __post_init__(self):
        if (
            not isinstance(self.id, str)
            or not self.id.strip()
            or self.symbol not in SYMBOLS
        ):
            raise ValueError("Expected a nonempty unit id and supported symbol")
        if self.echelon and self.echelon not in ECHELONS:
            raise ValueError("Unsupported echelon")
        if not re.fullmatch("#[0-9a-fA-F]{6}", self.fill):
            raise ValueError("Expected #RRGGBB fill")
        if (
            not isinstance(self.values, dict)
            or len(self.values) > 4
            or any(
                not isinstance(k, str) or not k.strip() or type(v) not in (int, str)
                for k, v in self.values.items()
            )
        ):
            raise ValueError("Use up to four named integer or text values")


def _text(group, x, y, value, size, width, **attrs):
    text = str(value)
    if len(text) * size * 0.7 > width:
        attrs.update(textLength=str(width), lengthAdjust="spacingAndGlyphs")
    ET.SubElement(
        group, "text", x=str(x), y=str(y), **{"font-size": str(size)}, **attrs
    ).text = text


def _draw(root, unit, x, y):
    group = ET.SubElement(
        root,
        "g",
        transform=f"translate({x} {y})",
        **{
            "data-unit": unit.id,
            "data-source": unit.source_id,
            "data-symbol": unit.symbol,
            "data-echelon": unit.echelon,
        },
    )
    ET.SubElement(group, "title").text = unit.label or unit.id
    ET.SubElement(
        group,
        "rect",
        x="1",
        y="1",
        width="118",
        height="118",
        fill=unit.fill,
        stroke="black",
    )
    _text(group, 60, 17, unit.label or unit.id, 14, 108)
    if unit.echelon:
        _text(group, 60, 34, ECHELONS[unit.echelon], 15, 90)
    frame = ET.SubElement(
        group, "g", fill="none", stroke="black", **{"stroke-width": "2.5"}
    )
    ET.SubElement(frame, "rect", x="27", y="39", width="66", height="38")
    if unit.symbol in ("infantry", "mechanized_infantry"):
        ET.SubElement(frame, "path", d="M27 39L93 77M27 77L93 39")
    if unit.symbol in ("armor", "mechanized_infantry"):
        ET.SubElement(frame, "rect", x="35", y="47", width="50", height="22", rx="11")
    if unit.symbol == "artillery":
        ET.SubElement(frame, "circle", cx="60", cy="58", r="5", fill="black")
    if unit.symbol == "reconnaissance":
        ET.SubElement(frame, "path", d="M27 77L93 39")
    if unit.symbol == "engineer":
        ET.SubElement(frame, "path", d="M39 48V68H81V48M60 48V68")
    for i, (name, value) in enumerate(unit.values.items()):
        span = 112 / len(unit.values)
        center = 4 + span * (i + 0.5)
        _text(group, center, 91, name, 10, span - 3)
        _text(group, center, 112, value, 19, span - 3, **{"data-field": name})


def sheet_svg(units, columns=6, size_mm=15):
    """Return a printable SVG with a separate group for each unit."""
    units = list(units)
    if type(columns) is not int or columns < 1:
        raise ValueError("columns must be a positive integer")
    if not units or len({u.id for u in units}) != len(units):
        raise ValueError("Provide units with unique ids")
    if type(size_mm) not in (int, float) or not math.isfinite(size_mm) or size_mm <= 0:
        raise ValueError("Expected positive finite size_mm")
    columns = min(columns, len(units))
    rows = math.ceil(len(units) / columns)
    root = ET.Element(
        "svg",
        xmlns="http://www.w3.org/2000/svg",
        width=f"{columns * size_mm}mm",
        height=f"{rows * size_mm}mm",
        viewBox=f"0 0 {columns * 120} {rows * 120}",
        **{"font-family": "sans-serif", "text-anchor": "middle"},
    )
    for index, unit in enumerate(units):
        _draw(root, unit, index % columns * 120, index // columns * 120)
    return ET.tostring(root, encoding="unicode")


def counter_svg(unit, size_mm=15):
    return sheet_svg([unit], size_mm=size_mm)
