"""Extract calibrated PDF grids and draw editable military unit counters."""

import argparse
import json
import math
import re
import xml.etree.ElementTree as ET
from dataclasses import asdict, dataclass, field
from hashlib import sha256
from pathlib import Path

import pymupdf
from PIL import Image


def _positive(value, name):
    if type(value) is not int or value < 1:
        raise ValueError(f"{name} must be a positive integer")


@dataclass(frozen=True)
class GridRegion:
    name: str
    bounds: tuple[float, float, float, float]
    rows: int
    columns: int
    gap_x: float = 0
    gap_y: float = 0

    def __post_init__(self):
        if not isinstance(self.name, str) or not re.fullmatch(
            "[A-Za-z0-9_-]+", self.name
        ):
            raise ValueError(
                "Use letters, digits, underscores or hyphens for region names"
            )
        _positive(self.rows, "rows")
        _positive(self.columns, "columns")
        if len(self.bounds) != 4 or not all(
            type(v) in (int, float) and math.isfinite(v) and v >= 0
            for v in (*self.bounds, self.gap_x, self.gap_y)
        ):
            raise ValueError(
                "Expected four nonnegative finite coordinates and nonnegative gaps"
            )
        x0, y0, x1, y1 = self.bounds
        if (
            x1 - x0 <= (self.columns - 1) * self.gap_x
            or y1 - y0 <= (self.rows - 1) * self.gap_y
        ):
            raise ValueError("Grid must leave positive cell dimensions")

    def cells(self):
        x0, y0, x1, y1 = self.bounds
        dx = (x1 - x0 + self.gap_x) / self.columns
        dy = (y1 - y0 + self.gap_y) / self.rows
        for row in range(self.rows):
            for col in range(self.columns):
                yield (
                    row + 1,
                    col + 1,
                    (
                        x0 + col * dx,
                        y0 + row * dy,
                        x0 + (col + 1) * dx - self.gap_x,
                        y0 + (row + 1) * dy - self.gap_y,
                    ),
                )


def extract_page(pdf, page_number, regions, output, dpi=300):
    """Write crops and manifest into a new directory. Page and cell indices start at 1."""
    _positive(page_number, "page_number")
    _positive(dpi, "dpi")
    regions = list(regions)
    if not regions or len({r.name.casefold() for r in regions}) != len(regions):
        raise ValueError("Provide at least one region with unique names")
    pdf, output = Path(pdf), Path(output)
    data = pdf.read_bytes()
    with pymupdf.open(stream=data, filetype="pdf") as doc:
        if page_number > len(doc):
            raise ValueError("Page outside document")
        page = doc[page_number - 1]
        width, height = page.rect.width, page.rect.height
        records = []
        for region in regions:
            if region.bounds[2] > width or region.bounds[3] > height:
                raise ValueError(f"{region.name} extends outside page")
            for row, column, box in region.cells():
                pixels = [round(v * dpi / 72) for v in box]
                if pixels[0] >= pixels[2] or pixels[1] >= pixels[3]:
                    raise ValueError("Empty pixel crop, increase DPI")
                key = f"p{page_number:04d}-{region.name}-r{row:03d}-c{column:03d}"
                records.append(
                    {
                        "id": key,
                        "region": region.name,
                        "row": row,
                        "column": column,
                        "bounds_pt": list(box),
                        "bounds_px": pixels,
                        "file": f"{key}.png",
                    }
                )
        manifest = {
            "schema": 1,
            "source": pdf.name,
            "source_sha256": sha256(data).hexdigest(),
            "page": page_number,
            "rotation": page.rotation,
            "page_size_pt": [width, height],
            "dpi": dpi,
            "regions": [dict(asdict(r), bounds=list(r.bounds)) for r in regions],
            "counters": records,
        }
        pix = page.get_pixmap(
            dpi=dpi, colorspace=pymupdf.csRGB, alpha=False, annots=False
        )
        image = Image.frombytes("RGB", (pix.width, pix.height), pix.samples)
    output.mkdir(parents=True, exist_ok=False)
    for record in records:
        path = output / record["file"]
        image.crop(record["bounds_px"]).save(path, dpi=(dpi, dpi))
        record["sha256"] = sha256(path.read_bytes()).hexdigest()
    (output / "manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
    )
    return manifest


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
    _positive(columns, "columns")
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    extract = commands.add_parser("extract")
    extract.add_argument("pdf", type=Path)
    sheet = commands.add_parser("sheet")
    for command in (extract, sheet):
        command.add_argument("config", type=Path)
        command.add_argument("output", type=Path)
    args = parser.parse_args()
    config = json.loads(args.config.read_text(encoding="utf-8"))
    if args.command == "extract":
        regions = [GridRegion(**r) for r in config.pop("regions")]
        extract_page(args.pdf, regions=regions, output=args.output, **config)
    else:
        svg = sheet_svg([Unit(**u) for u in config.pop("units")], **config)
        with args.output.open("x", encoding="utf-8") as stream:
            stream.write(svg)


if __name__ == "__main__":
    main()
