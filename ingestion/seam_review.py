"""Reproduce the frozen S04 contact sheets and verify the address comparison."""

import argparse
import hashlib
import json
import tempfile
from collections import Counter
from pathlib import Path

import cv2
import numpy as np
import pymupdf
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
MAP = ROOT / "data/map"
PDF = ROOT / "source/CampaignNorthAfrica.pdf"
FONT = Path("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
SIDES = ("west", "east")
JOINS = ("AB", "BC", "CD", "DE")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require(ok, location):
    if not ok:
        raise ValueError(f"Seam evidence mismatch at {location}")


def packet(out, name, image, scans, font):
    """Use the same order, label placement and clipping as the blind packets."""
    height, width = image.shape[:2]
    canvas = Image.new("RGB", (4 * 308, 314 * ((len(scans) + 3) // 4)), "white")
    draw = ImageDraw.Draw(canvas)
    rows = []
    for n, scan in enumerate(scans):
        x, y = scan["x"], scan["y"]
        l, t, r, b = max(0, x - 146), y - 138, min(width, x + 146), y + 138
        require(0 <= t < b <= height, scan["id"])
        crop = Image.fromarray(cv2.cvtColor(image[t:b, l:r], cv2.COLOR_BGR2RGB))
        u, v = n % 4 * 308 + 154, n // 4 * 314
        draw.text((u, v + 15), str(n + 1), font=font, fill="black", anchor="mm")
        left, top = u + l - x, v + 31
        canvas.paste(crop, (left, top))
        rows.append(dict(ordinal=n + 1, id=scan["id"], center=[x, y], crop=[l, t, r, b],
                         sheet_box=[left, top, left + r - l, top + b - t],
                         rgb_sha256=sha(crop.tobytes())))
    canvas.save(out / name)
    with Image.open(out / name) as check:
        for row in rows:
            require(sha(check.crop(row["sheet_box"]).tobytes()) == row["rgb_sha256"], row["id"])
    return rows


def regenerate(out):
    atlas = json.loads((MAP / "atlas.json").read_text())
    stitch = json.loads((MAP / "stitch.json").read_text())
    pairs = [h for h in atlas["hexes"] if len(h["scans"]) == 2]
    require(len(pairs) == len(stitch["aliases"]) == 91, "pair count")
    require({a["id"]: b["id"] for h in pairs for a, b in [h["scans"]]} == stitch["aliases"],
            "atlas aliases")
    require(all(h["id"] == h["scans"][1]["id"] for h in pairs), "canonical addresses")
    scans = {s["id"]: s for h in atlas["hexes"] for s in h["scans"]}
    font = ImageFont.truetype(str(FONT), 23)
    key = dict(pdf=PDF.relative_to(ROOT).as_posix(), pdf_sha256=digest(PDF),
               coordinates="One-based PDF pages, clockwise rotation applied. Zero-based half-open "
                           "xyxy boxes. RGB hashes over actual crop bytes, row-major, excluding white margins.",
               sheets={})
    samples = {}
    with pymupdf.open(PDF) as doc:
        for page, box in [(7, [214, 29, 575, 235]), (72, [25, 434, 594, 465])]:
            pix = doc[page - 1].get_pixmap(matrix=pymupdf.Matrix(2, 2), clip=pymupdf.Rect(*box))
            pix.save(out / f"p{page}.png")
            samples[f"p{page}"] = dict(page=page, box_pt=box, scale=2, rgb_sha256=sha(pix.samples))
        for i, panel in enumerate("ABCDE"):
            page = doc[187 + i]
            xref, = [entry[0] for entry in page.get_images()]
            data = doc.extract_image(xref)["image"]
            image = np.rot90(cv2.imdecode(np.frombuffer(data, np.uint8), cv2.IMREAD_COLOR),
                             -page.rotation // 90)
            height, width = image.shape[:2]
            for join in stitch["joins"]:
                seam = join["id"]
                if panel not in seam:
                    continue
                side = seam.index(panel)
                selected = sorted((h["scans"] for h in pairs if h["scans"][0]["panel"] == seam[0]),
                                  key=lambda pair: pair[0]["y"])
                require([[s[k] for s in pair for k in ("x", "y")] for pair in selected]
                        == join["controls"], seam + " controls")
                name = f"{seam}-{SIDES[side]}.png"
                crops = packet(out, name, image, [p[side] for p in selected], font)
                key["sheets"][name] = dict(page=i + 188, xref=xref, rotation=page.rotation,
                                           embedded_sha256=sha(data), size=[width, height],
                                           png_sha256=digest(out / name), crops=crops)
                # Separate assisted check of one intervening even row at each join.
                label = panel + ("1433", "1401")[side]
                x, y = scans[label]["x"], scans[label]["y"]
                l, t, r, b = max(0, x - 211), y - 325, min(width, x + 211), y + 325
                rgb = cv2.cvtColor(image[t:b, l:r], cv2.COLOR_BGR2RGB)
                samples[label] = dict(page=i + 188, crop=[l, t, r, b], rgb_sha256=sha(rgb.tobytes()))
                Image.fromarray(rgb).save(out / f"{label}.png")
            if panel in "CDE":
                # The chart names E4102. Use the same broad strip on each panel
                # without presuming that a corresponding printed E hex exists.
                l, t, r, b = 0, 3400, 560, 3940
                rgb = cv2.cvtColor(image[t:b, l:r], cv2.COLOR_BGR2RGB)
                label = f"{panel}-distance-example"
                samples[label] = dict(page=i + 188, crop=[l, t, r, b], rgb_sha256=sha(rgb.tobytes()))
                Image.fromarray(rgb).save(out / f"{label}.png")
            del image
    (out / "key.json").write_text(json.dumps(key, indent=2) + "\n")
    return key, samples


def compare(crop, readings, primary):
    """Intersect the frozen masks before comparing with any geometric address."""
    for value in readings.values():
        require(value is None or (len(value) == 4 and set(value) <= set("0123456789?")), crop["id"])
    aa, bb = (readings[r] or "????" for r in primary)
    literal = "".join(x if x == y else "?" for x, y in zip(aa, bb))
    disputed = [i for i, (x, y) in enumerate(zip(aa, bb), 1) if x != y]
    if disputed:
        status = "disputed"
    elif literal == "????":
        status = "unreadable"
    else:
        status = "partial" if "?" in literal else "visible"
    # Compare even the unbound observations, without granting them a vote.
    conflicts = {r: [i for i, (x, y) in enumerate(zip(mask or "????", crop["id"][1:], strict=True), 1)
                     if x not in ("?", y)] for r, mask in readings.items()}
    return dict(atlas_id=crop["id"], center=crop["center"], crop=crop["crop"],
                rgb_sha256=crop["rgb_sha256"], readings=readings, primary=primary, status=status,
                atlas_conflicts={r: v for r, v in conflicts.items() if v},
                literal=None if literal == "????" else literal, disputed_positions=disputed)


def evidence(out):
    key, samples = regenerate(out)
    inputs = {name: digest(MAP / name) for name in ["atlas.json", "stitch.json"]}
    readers = {}
    gaps = {}
    for side in SIDES:
        for reader in ("abc" if side == "west" else "ab"):
            path = f"seam-readings/{side}-{reader}.json"
            inputs[path] = digest(MAP / path)
            source = json.loads((MAP / path).read_text())
            require((source["side"], source["reader"]) == (side, reader), path)
            require(set(source["sheets"]) == ({"AB"} if reader == "c" else set(JOINS)), path)
            for seam, sheet in source["sheets"].items():
                frozen = key["sheets"][f"{seam}-{side}.png"]
                if sheet["sha256"] != frozen["png_sha256"]:
                    # Preserve the frozen claim verbatim and withhold provenance credit.
                    gaps[f"{seam}-{side}-{reader}"] = dict(path=path, recorded=sheet["sha256"],
                                                         actual=frozen["png_sha256"])
                rows = sheet["readings"]
                require([r["ordinal"] for r in rows] == [c["ordinal"] for c in frozen["crops"]],
                        path + " ordinals " + seam)
                readers[seam, side, reader] = [r["address"] for r in rows]
    require(set(gaps) == {"AB-west-b"}, "frozen digest discrepancy")
    pairs = []
    for seam in JOINS:
        west, east = (key["sheets"][f"{seam}-{side}.png"]["crops"] for side in SIDES)
        for n, crops in enumerate(zip(west, east, strict=True)):
            sides = {}
            for side, crop in zip(SIDES, crops):
                values = {r: readers[seam, side, r][n] for r in "abc" if (seam, side, r) in readers}
                primary = [r for r in values if f"{seam}-{side}-{r}" not in gaps]
                require(len(primary) == 2, crop["id"])
                result = compare(crop, values, primary)
                sheet = f"{seam}-{side}.png"
                sides[side] = dict(page=key["sheets"][sheet]["page"], sheet=sheet, **result)
            count = sum(s["status"] == "visible" for s in sides.values())
            levels = ("neither_complete", "one_complete", "both_complete")
            pairs.append(dict(join=seam, ordinal=n + 1, support=levels[count], **sides))
    sheets = {name: {k: v for k, v in row.items() if k != "crops"}
              for name, row in key["sheets"].items()}
    return dict(source=key["pdf"], pdf_sha256=key["pdf_sha256"], inputs=inputs,
                font_sha256=digest(FONT), key_sha256=digest(out / "key.json"),
                coordinates=key["coordinates"], sheets=sheets, samples=samples,
                packet_hash_mismatches=gaps,
                side_counts=dict(Counter(p[s]["status"] for p in pairs for s in SIDES)),
                pair_counts=dict(Counter(p["support"] for p in pairs)), pairs=pairs)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, help="Keep packets and key in a new directory")
    args = parser.parse_args()
    report = json.loads((MAP / "seam-review.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        out = args.output or Path(tmp)
        if args.output:
            out.mkdir(parents=True, exist_ok=False)
        actual = evidence(out)
        for key, value in actual.items():
            require(value == report["comparison"][key], key)
        print("Reproduced", actual["side_counts"], actual["pair_counts"])
        for packet in actual["packet_hash_mismatches"]:
            print("Unbound frozen sheet digest:", packet)


if __name__ == "__main__":
    main()
