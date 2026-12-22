"""Rebuild src/logo.rs from the launcher's badge (`brandLogo` in launcher/src/controls.ts)."""

import math
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[2] / "launcher/src/controls.ts"
COLOURS = {"#F5A800": "Gold", "#C8232B": "Red"}


def arc(start, rx, large, sweep, end):
    # A circle's arc (rx == ry), from the SVG notes on elliptical arcs.
    (x1, y1), (x2, y2) = start, end
    dx, dy = (x1 - x2) / 2, (y1 - y2) / 2
    span = dx * dx + dy * dy
    radius = max(rx, math.sqrt(span))
    k = math.sqrt(max(0.0, (radius * radius - span) / span)) * (-1 if large == sweep else 1)
    cx, cy = k * dy + (x1 + x2) / 2, -k * dx + (y1 + y2) / 2
    a = math.atan2(y1 - cy, x1 - cx)
    turn = (math.atan2(y2 - cy, x2 - cx) - a) % (2 * math.pi)
    if not sweep:
        turn -= 2 * math.pi
    return lambda t: (cx + radius * math.cos(a + turn * t), cy + radius * math.sin(a + turn * t))


def contours(d, dy):
    tokens = re.findall(r"[A-Za-z]|-?\d+(?:\.\d+)?", d)
    out, at, i, command = [], (0.0, 0.0), 0, ""

    def take(n):
        nonlocal i
        values = [float(v) for v in tokens[i:i + n]]
        i += n
        return values

    def curve(f, steps):
        out[-1] += [f(k / steps) for k in range(1, steps + 1)]
        return out[-1][-1]

    while i < len(tokens):
        if tokens[i].isalpha():
            command = tokens[i]
            i += 1
        if command == "Z":
            continue
        if command == "M":
            at = tuple(take(2))
            out.append([at])
            command = "L"
        elif command in "HVL":
            v = take(2 if command == "L" else 1)
            at = tuple(v) if command == "L" else (v[0], at[1]) if command == "H" else (at[0], v[0])
            out[-1].append(at)
        elif command in "QC":
            v = take(4 if command == "Q" else 6)
            points = [at, *zip(v[::2], v[1::2])]
            n = len(points) - 1
            big = max(math.dist(points[0], points[-1]), math.dist(points[0], points[1])) > 30
            at = curve(lambda t: tuple(
                sum(math.comb(n, j) * (1 - t) ** (n - j) * t ** j * p[axis] for j, p in enumerate(points))
                for axis in (0, 1)), 12 if big else 3)
        elif command == "A":
            r, _, _, large, sweep, x, y = take(7)
            at = curve(arc(at, r, large != 0, sweep != 0, (x, y)), 12)
        else:
            raise ValueError(command)
    # Quarter units keep the shape well under a pixel at the largest size it is drawn.
    return [[(round(x * 4), round((y + dy) * 4)) for x, y in c] for c in out]


def main():
    svg = re.search(r"brandLogo: `(.*?)`", SOURCE.read_text(encoding="utf-8"), re.S).group(1)
    # Only the first word belongs in the game: the second one is "LAUNCHER".
    shapes, dy, words = [], 0.0, 0
    for tag in re.findall(r"<[^>]+>", svg):
        field = dict(re.findall(r'([\w-]+)="([^"]*)"', tag))
        if tag.startswith("<g"):
            dy = float(re.search(r"translate\(0,(-?\d+)\)", tag).group(1))
        elif tag.startswith("</g"):
            dy = 0.0
        elif tag.startswith("<path"):
            word = dy == 0.0
            words += word
            if not word or words == 1:
                shapes.append(("Word" if word else COLOURS[field["fill"]], contours(field["d"], dy)))
        elif tag.startswith("<circle"):
            cx, cy, r = (float(field[k]) for k in ("cx", "cy", "r"))
            shapes.append((COLOURS[field["fill"]], (cx, cy + dy, r)))
    lines = ["//! Fireball's badge, made by assets/make-logo.py from the launcher's. Do not edit.", "",
             "use super::{Ink, Part};", "",
             "/// In paint order, in quarters of a 512-unit square.", "#[rustfmt::skip]",
             "pub(super) const PARTS: &[Part] = &["]
    for colour, shape in shapes:
        if isinstance(shape, tuple):
            x, y, r = (round(v * 4) for v in shape)
            lines.append(f"    Part::Disc(Ink::{colour}, ({x}, {y}), {r}),")
            continue
        lines.append("    Part::Word(&[" if colour == "Word" else f"    Part::Shape(Ink::{colour}, &[")
        for contour in shape:
            row = "        &["
            for point in contour:
                item = f"({point[0]}, {point[1]}), "
                if len(row) + len(item) > 116:
                    lines.append(row.rstrip())
                    row = "          "
                row += item
            lines.append(row.rstrip(", ") + "],")
        lines.append("    ]),")
    lines += ["];", ""]
    (HERE.parent / "src/widgets/logo.rs").write_text("\n".join(lines), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
