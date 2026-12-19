"""Export one archived counter face to an individual SVG or PNG."""

import argparse
from base64 import b64encode
from io import BytesIO
import json
import xml.etree.ElementTree as ET
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]


def export(key, output, *, back=False, root=ROOT):
    index = json.loads((root / "data/counters/index.json").read_text())
    record = next((item for item in index["counters"] if item["id"] == key), None)
    if not record:
        raise ValueError(f"Unknown counter {key}")
    face = record["back" if back else "front"]
    if not face:
        raise ValueError(f"No back is supplied for {key}")
    atlas = root / face["atlas"]
    tile = index["tile"]
    output = Path(output)
    if output.suffix.lower() == ".svg":
        # A single file can be opened without its parent atlas. Preserve the
        # already-decoded pixels losslessly, with no additional JPEG/WebP loss.
        x, y = face["x"], face["y"]
        stream = BytesIO()
        with Image.open(atlas) as image:
            image.crop((x, y, x + tile, y + tile)).save(stream, format="PNG")
        ns = "{http://www.w3.org/2000/svg}"
        svg = ET.Element(
            ns + "svg", viewBox=f"0 0 {tile} {tile}", width="12.7mm", height="12.7mm"
        )
        ET.SubElement(svg, ns + "title").text = face.get("label", record["label"])
        uri = "data:image/png;base64," + b64encode(stream.getvalue()).decode("ascii")
        ET.SubElement(svg, ns + "image", id=key, width=str(tile), height=str(tile), href=uri)
        ET.register_namespace("", ns[1:-1])
        ET.ElementTree(svg).write(output, encoding="utf-8")
    elif output.suffix.lower() == ".png":
        x, y = face["x"], face["y"]
        with Image.open(atlas) as image:
            image.crop((x, y, x + tile, y + tile)).save(output, dpi=(384, 384))
    else:
        raise ValueError("Choose an .svg or .png output file")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("id")
    parser.add_argument("output", type=Path)
    parser.add_argument("--back", action="store_true")
    args = parser.parse_args()
    export(args.id, args.output, back=args.back)
