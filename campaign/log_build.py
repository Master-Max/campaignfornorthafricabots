"""Rebuild the original printed form layers and their offline field catalog."""

import argparse
import json
import xml.etree.ElementTree as ET
from pathlib import Path

import pymupdf
from PIL import Image

from .fonts import font_css
from .log_forms import catalog
from .log_print import Paper


def source_image(doc, form):
    page = doc[form["page"] - 1]
    p, j, i = map(int, form["panel"])
    panels = 2 if p == 0 else 4
    w, h = page.rect.width / panels, page.rect.height / 2
    pix = page.get_pixmap(
        dpi=240,
        colorspace=pymupdf.csGRAY,
        clip=(i * w, j * h, (i + 1) * w, (j + 1) * h),
    )
    image = Image.frombytes("L", (pix.width, pix.height), pix.samples)
    if not j:
        image = image.transpose(
            Image.Transpose.ROTATE_270 if p else Image.Transpose.ROTATE_180
        )
    if form["panel"] == "011":
        image = image.crop(
            tuple(
                round(v * (image.width / 900 if k % 2 == 0 else image.height / 577))
                for k, v in enumerate(form["crop"])
            )
        )
    return image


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


def build(pdf, root):
    forms = catalog()
    for directory in ("assets/logs", "data/logs"):
        (root / directory).mkdir(exist_ok=True, parents=True)
    (root / "data/logs/forms.json").write_text(
        json.dumps(forms, indent=2, ensure_ascii=False) + "\n"
    )
    with pymupdf.open(pdf) as doc:
        for form in forms["forms"]:
            if form["page"] > len(doc):
                raise ValueError("Missing log sheet page")
            (root / form["asset"]).write_text(template(form) + "\n")
            print(form["id"], flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pdf", type=Path)
    parser.add_argument("--root", type=Path, default=Path("."))
    args = parser.parse_args()
    build(args.pdf, args.root)
