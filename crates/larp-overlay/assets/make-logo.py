"""Rebuild src/widgets/logo.rs from the launcher's mark (launcher/src/art/logo.svg). Needs shapely."""

import math
import re
from pathlib import Path

from shapely.geometry import Point, Polygon
from shapely.ops import unary_union

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[2] / "launcher/src/art/logo.svg"
# Quarter units keep the shape well under a pixel at the largest size it is drawn.
UNITS = 4


def arc(start, radius, large, sweep, end):
    # A circle's arc (rx == ry), from the SVG notes on elliptical arcs.
    (x1, y1), (x2, y2) = start, end
    dx, dy = (x1 - x2) / 2, (y1 - y2) / 2
    span = dx * dx + dy * dy
    radius = max(radius, math.sqrt(span))
    k = math.sqrt(max(0.0, (radius * radius - span) / span)) * (-1 if large == sweep else 1)
    cx, cy = k * dy + (x1 + x2) / 2, -k * dx + (y1 + y2) / 2
    a = math.atan2(y1 - cy, x1 - cx)
    turn = (math.atan2(y2 - cy, x2 - cx) - a) % (2 * math.pi)
    if not sweep:
        turn -= 2 * math.pi
    return lambda t: (cx + radius * math.cos(a + turn * t), cy + radius * math.sin(a + turn * t))


def polygon(d, steps=12):
    """One closed path of absolute M, Q, C, A and Z commands."""
    points = []
    for command, rest in re.findall(r"([MQCAZ])([^MQCAZ]*)", d):
        v = [float(n) for n in re.findall(r"-?\d+(?:\.\d+)?", rest)]
        size = {"M": 2, "Q": 4, "C": 6, "A": 7, "Z": 1}[command]
        for i in range(0, len(v), size):
            part = v[i:i + size]
            if command == "M":
                points.append((part[0], part[1]))
                continue
            if command == "A":
                r, _, _, large, sweep, x, y = part
                curve = arc(points[-1], r, large != 0, sweep != 0, (x, y))
            else:
                control = [points[-1], *zip(part[::2], part[1::2])]
                n = len(control) - 1

                def curve(t, control=control, n=n):
                    return tuple(sum(math.comb(n, j) * (1 - t) ** (n - j) * t ** j * p[axis]
                                     for j, p in enumerate(control)) for axis in (0, 1))
            points += [curve(k / steps) for k in range(1, steps + 1)]
    return Polygon(points).buffer(0)


def rings(shape):
    # A quarter of a unit is not visible, and it halves the points.
    shape = shape.simplify(0.25)
    for part in getattr(shape, "geoms", [shape]):
        for ring in (part.exterior, *part.interiors):
            yield [(round(x * UNITS), round(y * UNITS)) for x, y in ring.coords[:-1]]


def constant(name, note, shape):
    lines = [f"/// {note}", "#[rustfmt::skip]", f"pub(super) const {name}: &[&[(i16, i16)]] = &["]
    for ring in rings(shape):
        row = "    &["
        for x, y in ring:
            item = f"({x}, {y}), "
            if len(row) + len(item) > 116:
                lines.append(row.rstrip())
                row = "      "
            row += item
        lines.append(row.rstrip(", ") + "],")
    return [*lines, "];", ""]


def main():
    svg = re.sub(r"<metadata>.*?</metadata>", "", SOURCE.read_text(encoding="utf-8"), flags=re.S)
    mask, body = re.search(r"<mask.*?</mask>", svg, re.S).group(0), svg.split("</defs>")[1]
    edge, fill = body.split('<g fill="url(#fl)">')
    cuts = unary_union([polygon(d) for d in re.findall(r' d="([^"]+)"', mask)])
    flames, crescent = fill.split("</g><circle")
    circle = re.search(r'<circle cx="(\d+)" cy="(\d+)" r="(\d+)"', edge)
    x, y, r = map(float, circle.groups())
    ball = Point(x, y).buffer(r, quad_segs=16)
    stroke = float(re.search(r'stroke-width="(\d+)"', edge).group(1))
    outline = unary_union([ball, *map(polygon, re.findall(r' d="([^"]+)"', edge))]).buffer(stroke / 2, quad_segs=6)
    fire = unary_union([*map(polygon, re.findall(r' d="([^"]+)"', flames))]).difference(cuts).union(ball)
    moon = polygon(re.search(r' d="([^"]+)"', crescent).group(1))
    left, top, right, bottom = (round(v * UNITS) for v in outline.bounds)
    lines = ["//! Fireball's mark, made by assets/make-logo.py from the launcher's. Do not edit.", "",
             "/// What the mark fills, in the units below: left, top, right, bottom.",
             f"pub(super) const BOUNDS: [f32; 4] = [{left}.0, {top}.0, {right}.0, {bottom}.0];", "",
             *constant("OUTLINE", "The dark edge behind everything.", outline),
             *constant("FIRE", "The flames and the ball, shaded from left to right.", fire),
             *constant("CRESCENT", "The shade on the ball.", moon)]
    (HERE.parent / "src/widgets/logo.rs").write_text("\n".join(lines).rstrip() + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
