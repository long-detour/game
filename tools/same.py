#!/usr/bin/env python3
"""Does it still look the same? Compares pictures from before and after a change the way an eye would,
with NVIDIA's FLIP (BSD-3-Clause, https://github.com/NVlabs/flip): pip install flip-evaluator pillow

    python3 tools/same.py before.png after.png [-o seen.png]

Without other words the pictures are of the same size, from the same place and at the same moment:
`--screenshot` with `--at` and `--cam`, or `?at=&cam=` in the browser. `--tiles 2x4` looks at each picture in
a sheet by itself. `--noise other.png` is a second picture of *before*: grass in the wind and rain are
never twice the same, and only what differs more than that is from the change.

Seen from 70 cm on a 60 cm wide screen of 3840 pixels. 0 is the same, 1 is black against white.
"""
import argparse
import sys

import flip_evaluator
import numpy as np
from PIL import Image

# A single pixel from here on is one that an eye finds when the two pictures take turns.
SEEN = 0.15


def read(path):
    return np.asarray(Image.open(path).convert("RGB"), dtype=np.float32) / 255


def tiles(picture, across, down):
    """The pictures of a sheet, row by row."""
    high, wide = picture.shape[0] // down, picture.shape[1] // across
    return [picture[y * high:(y + 1) * high, x * wide:(x + 1) * wide] for y in range(down) for x in range(across)]


def difference(before, after):
    """How much an eye sees at each pixel, 0 to 1."""
    found, _, _ = flip_evaluator.evaluate(before.copy(), after.copy(), "LDR", applyMagma=False)
    return np.asarray(found, dtype=np.float32).reshape(before.shape[0], before.shape[1], -1)[..., 0]


def picture_of(found, before):
    """Before in grey, and red where an eye sees something."""
    grey = np.repeat(before.mean(axis=2, keepdims=True), 3, axis=2) * 0.45
    much = np.clip(found / 0.5, 0, 1)[..., None]
    return grey * (1 - much) + np.array([1.0, 0.25, 0.05], dtype=np.float32) * much


def main():
    words = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    words.add_argument("before")
    words.add_argument("after")
    words.add_argument("-o", "--out", help="before, after, and where they differ, side by side")
    words.add_argument("--tiles", default="1x1", help="pictures across and down in a sheet")
    words.add_argument("--noise", help="before, taken a second time")
    words.add_argument("--most", type=float, help="fail if the mean of a picture is above this")
    asked = words.parse_args()
    across, down = (int(n) for n in asked.tiles.split("x"))
    sheets = [read(path) for path in (asked.before, asked.after, asked.noise) if path]
    if len({sheet.shape for sheet in sheets}) > 1:
        sys.exit("The pictures have different sizes: " + ", ".join(f"{s.shape[1]}x{s.shape[0]}" for s in sheets))
    rows, worst = [], 0.0
    for n, (before, after, *again) in enumerate(zip(*(tiles(sheet, across, down) for sheet in sheets)), 1):
        found = difference(before, after)
        line = f"{n}: mean {found.mean():.4f}, one pixel in a hundred above {np.quantile(found, 0.99):.3f}, seen {(found > SEEN).mean():.2%}"
        over = found.mean()
        if again:
            by_itself = difference(before, again[0])
            over = max(over - by_itself.mean(), 0.0)
            line += f" | by itself: mean {by_itself.mean():.4f}, seen {(by_itself > SEEN).mean():.2%}"
        print(line)
        worst = max(worst, over)
        rows.append(np.hstack([before, after, picture_of(found, before)]))
    if asked.out:
        Image.fromarray((np.clip(np.vstack(rows), 0, 1) * 255).astype(np.uint8)).save(asked.out)
    if asked.most is not None and worst > asked.most:
        sys.exit(f"An eye sees a difference: {worst:.4f}, and {asked.most} is the most.")


if __name__ == "__main__":
    main()
