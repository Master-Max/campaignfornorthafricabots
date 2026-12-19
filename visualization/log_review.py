"""Write a static comparison of source print and sample form entries."""

from pathlib import Path
from xml.etree import ElementTree as ET

import pymupdf

from .compare import image_tag
from campaign.log_build import source_image
from campaign.logs import append, forms, new, save
from .log_render import render


def build():
    sample = append(
        new("vehicle-repair"),
        actor="Example clerk",
        turn=1,
        stage="A",
        at="2026-01-01T12:00:00+00:00",
        values={
            "vehicles.01.location": "Workshop A",
            "vehicles.01.type": "Light truck",
            "vehicles.01.count": 3,
            "vehicles.01.state": "Inspection",
            "vehicles.02.location": "Workshop B",
            "vehicles.02.type": "Heavy truck",
            "vehicles.02.count": 1,
            "vehicles.02.state": "Awaiting parts",
        },
        note="Sample entries for checking the form. Verify the remaining vehicle count.",
    )
    sample = append(
        sample,
        actor="Example reviewer",
        turn=1,
        stage="B",
        at="2026-01-01T12:15:00+00:00",
        values={"vehicles.01.count": 2},
        note="Count corrected from three to two.",
    )
    save(sample, "data/logs/example.json")
    filled = render(sample)
    Path("assets/logs/example.svg").write_text(filled)
    with pymupdf.open("source/CampaignNorthAfrica.pdf") as doc:
        scan = source_image(doc, forms()[sample["form"]])
    scan.thumbnail((1350, 1750))
    before = image_tag(scan, "Original vehicle repair sheet, PDF page 181")
    after = ET.fromstring(filled)
    # Crop both views to exactly the same paper area, above the additional notes.
    after.set("height", "850")
    after.set("viewBox", "0 0 660 850")
    vector = ET.tostring(after, encoding="unicode")
    # The zoom references the same SVG group, keeping the review self-contained.
    html = f"""<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Vehicle repair form comparison</title>
<style>
*{{box-sizing:border-box}}html,body,main{{margin:0;padding:0;background:transparent}}
body{{color:var(--foreground,#242620);font:14px/1.45 var(--font-sans,system-ui,sans-serif)}}
main{{max-width:728px}}.pair{{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px}}
figure{{margin:0;min-width:0}}figcaption{{margin-bottom:6px;font-size:13px;font-weight:600}}
small,p{{color:var(--muted-foreground,#696b65)}}p{{font-size:13px;margin:8px 0 0}}
img,svg{{display:block;width:100%;height:auto;background:white}}
.paper,.zoom{{overflow:hidden;border-radius:var(--radius,4px);outline:1px solid var(--border,#8885);outline-offset:-1px}}
.paper{{aspect-ratio:660/850}}.zoom{{aspect-ratio:325/120}}.zoom img{{width:203.077%;transform:translate(-5.76%,-19.41%)}}
h2{{font:600 14px/1.5 var(--font-sans,system-ui,sans-serif);margin:16px 0 6px}}
@media(prefers-color-scheme:dark){{body{{color:var(--foreground,#eee)}}small,p{{color:var(--muted-foreground,#bbb)}}}}
</style><body><main>
<div class="pair"><figure><figcaption>A · PDF scan <small>p. 181</small></figcaption><div class="paper">{before}</div></figure>
<figure><figcaption>B · Filled SVG</figcaption><div class="paper">{vector}</div></figure></div>
<h2>First two repair entries</h2>
<div class="pair"><div class="zoom">{before}</div><div class="zoom"><svg viewBox="38 165 325 120" aria-label="Enlarged location and type fields"><use href="#print"/><use href="#entries"/></svg></div></div>
<p>Blue text is sample data. The two views show the same portion of the original sheet. The example file keeps the correction history and notes below the form.</p>
</main></body></html>"""
    Path("visualization/review-logs.html").write_text(html, encoding="utf-8")


if __name__ == "__main__":
    build()
