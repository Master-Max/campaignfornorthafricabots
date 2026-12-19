"""Extract calibrated PDF grids and draw editable military unit counters."""

import argparse
import json
import math
import re
from dataclasses import asdict, dataclass
from hashlib import sha256
from pathlib import Path

import pymupdf
from PIL import Image

from campaign.counter_render import ECHELONS, SYMBOLS, Unit, counter_svg, sheet_svg

__all__ = ["GridRegion", "extract_page", "ECHELONS", "SYMBOLS", "Unit", "counter_svg", "sheet_svg"]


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
