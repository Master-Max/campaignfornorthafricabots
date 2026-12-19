"""Addressable SVG viewports on the preserved counter scan atlases."""

from html import escape
import json
from pathlib import Path


def svg_sheet(name, groups):
    """Use one relative image reference for the whole sheet, without tracing."""
    source = escape(name, quote=True)
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 3840 1920">\n'
        f'<defs><image id="source-{source}" width="3840" height="1920" href="{source}.webp"/></defs>\n'
        + "\n".join(
            f'<g transform="translate({x} {y})"><g id="{key}"><title>{escape(label)}</title>'
            f'<svg width="192" height="192" viewBox="{x} {y} 192 192" overflow="hidden">'
            f'<use href="#source-{source}"/></svg></g></g>'
            for x, y, key, label in groups
        )
        + "\n</svg>\n"
    )


def rebuild(root):
    """Rebuild only the lightweight SVG wrappers. WebP bytes remain unchanged."""
    sheets = {}
    for counter in json.loads((root / "data/counters/index.json").read_text())["counters"]:
        for face in (counter["front"], counter["back"]):
            if face:
                path = (root / face["atlas"]).with_suffix(".svg")
                sheets.setdefault(path, []).append((
                    face["x"], face["y"], counter["id"], face.get("label", counter["label"])
                ))
    for path, groups in sheets.items():
        path.write_text(svg_sheet(path.stem, sorted(groups, key=lambda g: g[2])), encoding="utf8")


if __name__ == "__main__":
    rebuild(Path("."))
