"""Estimate candidate transport crossings from the printed panel artwork."""

from collections import Counter
import json
from pathlib import Path

import cv2
import numpy as np
import pymupdf

ROOT = Path(__file__).resolve().parents[1]


def sampler(direction):
    """Sample rays crossing a shared edge from either side in normal coordinates."""
    base = np.radians(
        {"E": 0, "SE": 60, "SW": 120, "W": 180, "NE": -60, "NW": -120}[direction]
    )
    angles = np.radians(np.arange(-48, 49, 4))[:, None, None]
    offset = np.arange(-72, 73, 2)[None, :, None]
    t = np.arange(-50, 51, 4)[None, None, :]
    # Offset along the common edge, with parallel lines spaced 2 pixels
    # apart normal to the sampled line, including oblique crossings.
    x = t * np.cos(angles)
    y = offset / np.cos(angles) + t * np.sin(angles)
    u = x * np.cos(base) - y * np.sin(base)
    v = x * np.sin(base) + y * np.cos(base)
    return (
        np.rint(u / 2).astype(np.int32),
        np.rint(v / 2).astype(np.int32),
        np.abs(offset[:, :, 0] / np.cos(angles[:, :, 0])) <= 52,
    )


def score(ink, x, y, rays):
    u, v, valid = rays
    sample = ink[y + v, x + u]
    # Mean darkness on each side of the midpoint. Exclude the grid itself.
    profile = np.minimum(
        sample[:, :, :12].mean(axis=2), sample[:, :, -12:].mean(axis=2)
    )
    k = profile[:, :, 0]
    c = profile[:, :, 1]

    def side(a, n):
        return (np.roll(a, n, axis=1) + np.roll(a, -n, axis=1)) * 0.5

    # Track, paired road strokes with a light center, and blue rail.
    track = 0.52 * k + 0.48 * side(k, 1) - 0.65 * side(k, 5)

    def both(a, n):
        return np.minimum(np.roll(a, n, axis=1), np.roll(a, -n, axis=1))

    road = (
        0.7 * both(k, 3)
        + 0.15 * (both(k, 2) + both(k, 4))
        - 0.55 * k
        - 0.23 * side(k, 7)
    )
    # Require a thin center rail and transverse sleeper evidence.
    sleepers = np.minimum(
        np.roll(sample[:, :, :, 1], 5, axis=1), np.roll(sample[:, :, :, 1], -5, axis=1)
    )
    rail = 0.8 * c + 0.2 * side(c, 1) - 0.65 * side(c, 5) + 0.6 * sleepers.mean(axis=2)
    result = []
    for a in (track, road, rail):
        a[~valid] = -1
        i, j = np.unravel_index(a.argmax(), a.shape)
        result.append(
            [
                round(float(a[i, j]), 3),
                int(i) * 4 - 48,
                int(j) * 2 - 72,
                round(float(k[i, j]), 2),
                round(float(sleepers[i, j].mean()), 3),
                round(float(sample[i, j, :, 1].mean()), 3),
                round(
                    float(
                        np.minimum(
                            sample[i, j - 3, :, 0], sample[i, j + 3, :, 0]
                        ).mean()
                    ),
                    3,
                ),
            ]
        )
    return result


def pairs(tiles):
    indexed = {t["id"]: t for t in tiles}
    for key, tile in indexed.items():
        if tile.get("synthetic_id"):
            continue
        for direction, other in tile["neighbors"].items():
            if key >= other:
                continue
            a, b = tile["scans"], indexed[other]["scans"]
            shared = [(s, t) for s in a for t in b if s["panel"] == t["panel"]]
            if shared:
                s, t = shared[-1]
                yield (
                    key,
                    other,
                    direction,
                    s["panel"],
                    (s["x"] + t["x"]) / 2,
                    (s["y"] + t["y"]) / 2,
                )
            else:
                # The even-row join has no common sheet. Sample assembled pixels.
                yield key, other, direction, None, 0, 0


def masks(image):
    a = cv2.resize(image, None, fx=0.5, fy=0.5, interpolation=cv2.INTER_AREA)
    a = cv2.GaussianBlur(a, (3, 3), 0.7)
    b, g, r = cv2.split(a)
    dark = (
        (r < 151)
        & (g < 148)
        & (b < 148)
        & (cv2.absdiff(r, g) < 36)
        & (cv2.absdiff(g, b) < 46)
    )
    blue = (r < 116) & (cv2.subtract(g, r) > 22) & (b > 98) & (g > 95) & (g < 179)
    return np.stack((dark, blue), axis=-1).astype(np.float32)


def alignment(image, direction, x, y, ray):
    base = np.radians(
        {"E": 0, "SE": 60, "SW": 120, "W": 180, "NE": -60, "NW": -120}[direction]
    )
    angle = np.radians(ray[1])
    # Re-sample 128px along the leading orientation at native scan resolution.
    o = ray[2] / np.cos(angle)
    t = np.arange(-64, 65)[None, :]
    r = np.arange(-17, 18)[:, None]
    a = base + angle
    u = x - np.sin(base) * o + t * np.cos(a) - r * np.sin(a)
    v = y + np.cos(base) * o + t * np.sin(a) + r * np.cos(a)
    return cv2.remap(image, u.astype("float32"), v.astype("float32"), cv2.INTER_LINEAR)


def details(image, v):
    key, other, d, s, x, y, track, road, rail = v
    if rail[0] > 0.14:
        patch = alignment(image, d, x, y, rail)
        b, g, r = cv2.split(cv2.GaussianBlur(patch, (5, 5), 1.1).astype("int16"))
        blue = ((g - r) > 21) & (r < 140) & (g > 96) & (g < 186) & (b > 94) & (b < 217)
        outer = (blue[4:10].mean(0) + blue[25:31].mean(0)) / 2
        mid = blue[14:21].max(0)
        peaks = np.flatnonzero(outer > 0.54)
        groups = np.split(peaks, np.flatnonzero(np.diff(peaks) > 4) + 1)
        centers = [int(c.mean()) for c in groups if 2 <= len(c) <= 14]
        period = sum(27 <= b - a <= 46 for a, b in zip(centers, centers[1:]))
        rail.extend(
            [
                round(float(mid.mean()), 2),
                round(float(outer.mean()), 2),
                len(centers),
                period,
            ]
        )
    if road[0] > 0.11:
        patch = alignment(image, d, x, y, road)
        b, g, r = cv2.split(cv2.GaussianBlur(patch, (3, 3), 0.8).astype("int16"))
        ink = (r < 158) & (g < 150) & (b < 150) & (abs(r - g) < 35) & (abs(g - b) < 48)
        paired = ink[8:15].max(0) & ink[20:27].max(0) & ~ink[16:19].min(0)
        road.extend([round(float(paired.mean()), 2)])


def extract():
    atlas = json.loads((ROOT / "data/map/atlas.json").read_text())
    edges = list(pairs(atlas["hexes"]))
    rays = {d: sampler(d) for d in ("E", "SE", "SW", "W", "NW", "NE")}
    out = []
    with pymupdf.open(ROOT / "source/CampaignNorthAfrica.pdf") as doc:
        for i, panel in enumerate("ABCDE"):
            page = doc[187 + i]
            raw = np.frombuffer(
                doc.extract_image(page.get_images()[0][0])["image"], np.uint8
            )
            image = np.rot90(
                cv2.imdecode(raw, cv2.IMREAD_COLOR), -page.rotation // 90
            ).copy()
            ink = np.pad(masks(image), ((90, 90), (90, 90), (0, 0)))
            for key, other, d, s, x, y in edges:
                if s != panel:
                    continue
                u, v = round(x / 2), round(y / 2)
                scores = score(ink, u + 90, v + 90, rays[d])
                row = [key, other, d, s, x, y, *scores]
                details(image, row)
                out.append(row)
            print(panel, len(out), flush=True)
    return out


def seam_scores(tiles):
    from .stitch_crop import region

    mosaic = json.loads((ROOT / "data/map/stitch.json").read_text())
    rays = {d: sampler(d) for d in ("E", "SE", "SW", "W", "NW", "NE")}
    for key, other, d, s, x, y in pairs(tiles):
        if s is not None:
            continue
        (x, y), (u, v) = [mosaic["centers"][k] for k in [key, other]]
        x, y = round((x + u) / 2), round((y + v) / 2)
        image = np.array(region(mosaic, (x - 160, y - 160, x + 160, y + 160)))[
            :, :, ::-1
        ].copy()
        row = [key, other, d, None, 160, 160, *score(masks(image), 80, 80, rays[d])]
        details(image, row)
        yield row


# Direct readings from the original rotated scans, by printed hex crossing.
# These are review leads, separate from independent verification.
READINGS = {
    ("A0433", "B0401"): ["track"],
    ("A2633", "B2601"): ["track"],
    ("A3033", "B3001"): ["track"],
    ("A5033", "B5001"): ["track"],
    ("B1233", "C1201"): ["track"],
    ("C3633", "D3601"): ["track", "unfinished_railroad"],
    ("C4033", "D4001"): ["road"],
    ("D2033", "E2001"): ["track"],
    ("A2629", "A2730"): ["road"],
    ("A2529", "A2629"): ["road"],
    ("A2530", "A2629"): ["track"],
    ("A2629", "A2630"): ["track"],
    ("A4130", "A4229"): ["railroad"],
    ("A4129", "A4130"): ["track"],
    ("A4130", "A4131"): ["track"],
    ("B4920", "B4921"): ["track"],
    ("B4921", "B4922"): ["track"],
    ("B4820", "B4921"): ["track"],
    ("C3821", "C3921"): ["track", "unfinished_railroad"],
    ("C3722", "C3821"): ["track", "unfinished_railroad"],
    ("C4507", "C4508"): ["unfinished_road"],
    ("C4508", "C4509"): ["unfinished_road"],
    ("C4408", "C4508"): ["track"],
    ("D3714", "D3715"): ["road", "railroad"],
    ("E3513", "E3613"): ["road", "railroad"],
}


def classify(track, road, rail):
    """Heuristic image scores are not calibrated probabilities."""
    if len(road) > 7 and road[7] >= 0.39:
        yield ("road" if road[7] >= 0.66 else "unfinished_road"), road[7]
    elif track[0] >= 0.37 and track[6] < 0.22 and track[3] < 1:
        yield "track", track[0]
    elif (track[0] >= 0.28 and track[6] < 0.18) or (len(road) > 7 and road[7] >= 0.31):
        yield "transport_unknown", max(track[0], road[0])
    if len(rail) > 7 and rail[7] >= 0.52 and rail[8] < 0.23 and rail[10] >= 1:
        yield ("railroad" if rail[7] >= 0.90 else "unfinished_railroad"), rail[7]


def records(tiles, samples):
    indexed = {h["id"]: h for h in tiles}
    for key, other, d, panel, x, y, track, road, rail in samples:
        if panel is None:
            a, b = [indexed[k]["scans"][-1] for k in (key, other)]
        else:
            a, b = [
                next(s for s in indexed[k]["scans"] if s["panel"] == panel)
                for k in (key, other)
            ]
        pair = key, other
        candidates = dict(classify(track, road, rail))
        for kind in READINGS.get(pair, candidates):
            observed = pair in READINGS
            row = dict(
                hex=key,
                to=other,
                kind=kind,
                status="observed" if observed else "candidate",
                page=188 + "ABCDE".index(a["panel"]),
                scan_id=a["id"] + "/" + b["id"],
                note="Visual reading of printed crossing, pending review"
                if observed
                else "Line-pattern estimate only, check both sides of printed edge",
            )
            if not observed:
                row["score"] = candidates[kind]
            if not panel:
                row["other_page"] = 188 + "ABCDE".index(b["panel"])
                row["note"] += " (registered sheet join)"
            yield row


def write(samples):
    tiles = json.loads((ROOT / "data/map/atlas.json").read_text())["hexes"]
    samples.extend(seam_scores(tiles))
    rows = sorted(records(tiles, samples), key=lambda r: (r["hex"], r["to"], r["kind"]))
    target = ROOT / "data/features/routes.jsonl"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("".join(json.dumps(r, sort_keys=True) + "\n" for r in rows))
    print(
        len(samples),
        "edges sampled,",
        len(rows),
        "leads,",
        Counter(r["kind"] for r in rows),
    )
    print(
        Counter(r["status"] for r in rows),
        sum(1 for e in samples if e[3] is None),
        "seams",
    )


if __name__ == "__main__":
    write(extract())
