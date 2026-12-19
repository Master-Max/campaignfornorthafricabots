"""Fill the paper form with a snapshot of the recorded entries."""

import io
import textwrap
import xml.etree.ElementTree as ET
from base64 import b64encode

from campaign.logs import ROOT, current, forms

NS = "http://www.w3.org/2000/svg"


def _wrap(value, columns):
    return [
        line
        for para in value.splitlines()
        for line in (textwrap.wrap(para, width=columns, break_on_hyphens=False) or [""])
    ]


def render(log, *, background="native", pdf=ROOT / "source/CampaignNorthAfrica.pdf"):
    """Fill the SVG, adding a separate lower margin for notes and long values."""
    state = current(log)
    form = forms()[log["form"]]
    ET.register_namespace("", NS)
    svg = ET.parse(ROOT / form["asset"]).getroot()
    if background == "scan":
        import pymupdf
        from campaign.log_build import source_image

        with pymupdf.open(pdf) as doc:
            source = source_image(doc, form)
        stream = io.BytesIO()
        source.save(stream, format="PNG")
        svg.remove(svg.find("{*}style"))
        layer = svg.find(".//*[@id='print']")
        layer.clear()
        layer.set("id", "print")
        ET.SubElement(
            layer,
            "image",
            width=str(form["width"]),
            height=str(form["height"]),
            preserveAspectRatio="none",
            href="data:image/png;base64," + b64encode(stream.getvalue()).decode(),
        )
    elif background != "native":
        raise ValueError("Use native or scan for the background")
    elif not log["entries"]:
        return (ROOT / form["asset"]).read_text()
    ink = ET.SubElement(
        svg,
        "g",
        {
            "id": "entries",
            "font-family": "DejaVu Sans Mono, monospace",
            "fill": "#114984",
        },
    )
    notes = []
    for field in form["fields"]:
        k = field["id"]
        if k not in state:
            continue
        x, y, w, h = field["box"]
        val = state[k]
        if val is True:
            ET.SubElement(
                ink,
                "path",
                {
                    "data-field": k,
                    "d": f"M{x} {y}l{w} {h}m0 {-h}l{-w} {h}",
                    "stroke": "#114984",
                    "stroke-width": "1.4",
                },
            )
            continue
        # Keep a readable minimum size. Overflow text also appears in the ledger.
        size = min(14, h * 0.71)
        while True:
            lines = _wrap(val, max(1, int(w / (size * 0.64))))
            if len(lines) * size * 1.15 <= h or size <= 5:
                break
            size = max(5, size - 0.5)
        capacity = max(1, int(h / (size * 1.15)))
        if len(lines) > capacity:
            notes.append((field["label"], val))
            lines = lines[:capacity]
            lines[-1] = lines[-1][:-1] + "…"
        for i, line in enumerate(lines):
            ypos = y + h / 2 + size * (0.33 + 1.15 * (i - (len(lines) - 1) / 2))
            ET.SubElement(
                ink,
                "text",
                {
                    "data-field": k,
                    "x": str(x + w / 2),
                    "y": f"{ypos:.2f}",
                    "font-size": str(size),
                    "text-anchor": "middle",
                },
            ).text = line
    for i, e in enumerate(log["entries"], 1):
        if e["note"].strip():
            prefix = f"{i}   {e['actor']}   {e['at']}"
            if e["turn"]:
                prefix += f"   Turn {e['turn']}"
            if e["stage"]:
                prefix += f"   Stage {e['stage']}"
            notes.append((prefix, e["note"]))
    if notes:
        w, h = form["width"], form["height"]
        y = h + 14
        ledger = ET.SubElement(ink, "g", id="ledger")
        ET.SubElement(ledger, "path", d=f"M12 {h} H{w - 12}", stroke="#214148")
        for heading, note in notes:
            for content, color in ((heading, "#375451"), (note, "#114984")):
                for line in _wrap(content, int((w - 32) / 6.5)):
                    ET.SubElement(
                        ledger,
                        "text",
                        x="16",
                        y=str(y),
                        fill=color,
                        **{"font-size": "10"},
                    ).text = line
                    y += 13
            y += 8
        svg.set("height", str(y))
        svg.set("viewBox", f"0 0 {w} {y}")
    return ET.tostring(svg, encoding="unicode") + "\n"
