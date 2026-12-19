"""Trace the printed inks of calibrated counter tiles into SVG paths."""

import cv2
import numpy as np


def outline(mask, tolerance=0.75):
    # Compound paths with even-odd fill keep letter counters and nested rings.
    contours, _ = cv2.findContours(
        mask.astype("uint8"), cv2.RETR_LIST, cv2.CHAIN_APPROX_SIMPLE
    )
    paths = []
    for contour in contours:
        if cv2.contourArea(contour) < 5:
            continue
        points = cv2.approxPolyDP(contour, tolerance, True).reshape(-1, 2)
        if len(points) >= 3:
            paths.append("M" + " ".join(f"{x},{y}" for x, y in points.tolist()) + "Z")
    return "".join(paths)


def trace(tile, faction):
    """Use ink-specific channels to retain pale text, stripes and knockout stars."""
    a = cv2.GaussianBlur(np.asarray(tile), (5, 5), 0.77)
    r, g, b = cv2.split(a)
    bg = np.median(a[10:-10:4, 10:-10:4], axis=(0, 1)).astype(int)
    ink = "#393a2e"
    stripe = None
    if faction == "British":
        mask = g > 139
        ink = "#fffaf0"
        stripe = r < 233
    elif faction == "Italian Blackshirt":
        mask = r > 150
        ink = "#ffc526"
        stripe = (r > 119) & (r < 175)
    elif faction == "New Zealand":
        mask = g > 130
        ink = "#ffd348"
        stripe = r < 227
    elif faction == "South African":
        mask = g < 130
        ink = "#bb4822"
        stripe = r > 232
    elif faction == "Commonwealth":
        mask = (g < 194) & (r > 170)
        ink = "#fa663d"
    elif faction == "Allied":
        mask = r < 161
        stripe = g > 166
    elif faction in ("Australian", "Indian"):
        mask = r < (161 if faction == "Australian" else 158)
        stripe = (r > 224) if faction == "Indian" else (r < 225)
    elif faction in ("Italian", "German"):
        mask = r < (177 if faction == "Italian" else 153)
        stripe = b < (113 if faction == "Italian" else 83)
    else:
        mask = r < (150 if bg[0] < 225 else 162)
        if faction in ("Axis", "Allies"):
            mask = r < (150 if bg[0] < 225 else 175)
    # Remove thin edge shadows from the die cuts. Keep symbols touching
    # the sides on continuous track, road and barbed wire markers.
    if faction != "Neutral":
        mask[:, :5] = mask[:, -5:] = False
    mask[:3] = mask[-3:] = False
    layers = [
        f'<rect width="192" height="192" fill="#{bg[0]:02x}{bg[1]:02x}{bg[2]:02x}"/>'
    ]
    if stripe is not None:
        rows = np.flatnonzero(stripe[:, 12:-12].mean(1) > 0.49)
        rows = rows[(rows > 20) & (rows < 130)]
        if len(rows) > 20:
            lo, hi = rows[0], rows[-1] + 1
            if faction == "Italian Blackshirt":
                mask[lo:hi] = r[lo:hi] > 184
            elif faction == "New Zealand":
                mask[lo:hi] = g[lo:hi] > 113
            elif faction == "South African":
                mask[lo:hi] = g[lo:hi] < 155
            elif faction == "Indian":
                mask[lo:hi] = r[lo:hi] < 188
            elif faction == "German":
                mask[lo:hi] = g[lo:hi] < 155
            color = np.median(a[lo:hi][stripe[lo:hi]], axis=0).astype(int)
            layers.append(
                f'<rect y="{lo}" width="192" height="{hi - lo}" fill="#{color[0]:02x}{color[1]:02x}{color[2]:02x}"/>'
            )
    # Registration crosses can extend into corners, outside the printed field.
    if faction != "Neutral":
        mask[:, :7] = mask[:, -7:] = False
        for rows in (slice(0, 34), slice(-34, None)):
            mask[rows, :25] = mask[rows, -25:] = False
    for color, layer in [
        (ink, mask),
        ("#fffdf6", b > 160 if faction == "Neutral" else None),
    ]:
        if layer is not None and (path := outline(layer)):
            layers.append(f'<path fill="{color}" fill-rule="evenodd" d="{path}"/>')
    return "".join(layers)


def svg_sheet(groups):
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 3840 1920">\n'
        + "\n".join(
            f'<g transform="translate({x} {y})"><g id="{key}">{art}</g></g>'
            for x, y, key, art in groups
        )
        + "\n</svg>\n"
    )
