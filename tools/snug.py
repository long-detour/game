"""snug.py PLANT.bin PLANT.webp OUT.bin: cuts every flat card of leaves close round its leaves.

A card is a rectangle with a photograph of a spray, and two thirds of a birch's or a pine's are empty.
The graphics card works on those pixels all the same, in the picture, the mirror and each shadow map, and
throws them away. Here a few straight cuts take away what they can; the leaves stay where they were.
Each cut costs a triangle. Cards that are bent already follow their branch and are left alone."""
import struct
import sys

import cv2
import numpy as np
from PIL import Image

CUTS = 3
# What the shaders still show is above 0.4. Small copies of the photograph spread an edge: some room for it.
SEEN = 0.2
ROOM = 3


def without(shape, a, b):
    """What's left of a convex shape on the left of the line from a to b."""
    far = (b - a)[0] * (shape - a)[:, 1] - (b - a)[1] * (shape - a)[:, 0]
    left = []
    for i, (p, d) in enumerate(zip(shape, far)):
        q, e = shape[i - 1], far[i - 1]
        if d * e < -1e-9:
            left.append(q + (p - q) * e / (e - d))
        if d >= -1e-9:
            left.append(p)
    return np.array(left)


def area(shape):
    x, y = shape.T
    return np.dot(x, np.roll(y, -1)) - np.dot(y, np.roll(x, -1))


def close_shape(points, wide, tall):
    """The card after the CUTS that take away most of it, and none of the points."""
    shape = np.array([[0, 0], [wide, 0], [wide, tall], [0, tall]], "f8")
    round_all = cv2.convexHull(points.astype("f4")).reshape(-1, 2).astype("f8")
    if area(round_all) < 0:
        round_all = round_all[::-1]
    sides = list(zip(round_all, np.roll(round_all, -1, 0)))
    for _ in range(CUTS):
        shape = min((without(shape, a, b) for a, b in sides), key=area)
    return shape


def shape_for(alpha, low, high):
    """The shape for the part of the photograph from low to high, from 0 to 1 across the card."""
    (x0, y0), (x1, y1) = np.floor(low).astype(int), np.ceil(high).astype(int)
    seen = (alpha[y0:y1, x0:x1] >= SEEN).astype("u1")
    seen = cv2.dilate(seen, np.ones((2 * ROOM + 1, 2 * ROOM + 1), "u1"))
    ys, xs = np.nonzero(seen)
    # A pixel's four corners, or the shape would cut it in half.
    points = np.concatenate([np.c_[xs + i, ys + k] for i in (0, 1) for k in (0, 1)]) + [x0, y0]
    points = np.clip(points, low, high) - low
    return close_shape(points, *(high - low)) / (high - low)


def cut(vertices, indices, alpha):
    size = np.array(alpha.shape[::-1])
    out, corners, shapes, areas = [], [], {}, []
    for first in range(0, len(vertices), 4):
        card = vertices[first : first + 4]
        uv = card[:, 6:8] * size
        low, high = uv.min(0), uv.max(0)
        key = tuple(np.r_[low, high].round(2))
        if key not in shapes:
            shapes[key] = shape_for(alpha, low, high)
        # Which corner of the card is where in the photograph.
        where = ((uv - low) / (high - low)).round().astype(int)
        at = {tuple(w): v for w, v in zip(where, card)}
        x, y = shapes[key].T[:, :, None]
        new = (1 - y) * ((1 - x) * at[0, 0] + x * at[1, 0]) + y * ((1 - x) * at[0, 1] + x * at[1, 1])
        new[:, 3:6] /= np.linalg.norm(new[:, 3:6], axis=1)[:, None]
        begin = sum(map(len, out))
        out.append(new)
        corners += [[begin, begin + i, begin + i + 1] for i in range(1, len(new) - 1)]
        areas.append(cv2.contourArea(shapes[key].astype("f4")))
    return np.concatenate(out), np.array(corners).ravel(), np.mean(areas)


def main(model, photo, to):
    data = open(model, "rb").read()
    alpha = np.asarray(Image.open(photo).convert("RGBA"))[..., 3] / 255.0
    parts, at = [], 28
    while at < len(data):
        n, m = struct.unpack_from("<2I", data, at)
        vertices = np.frombuffer(data, "<f4", n * 10, at + 8).reshape(-1, 10)
        indices = np.frombuffer(data, "<u2", m, at + 8 + n * 40)
        at += 8 + n * 40 + m * 2
        parts.append((vertices, indices))
    leaves, indices = parts[0]
    cards = indices.reshape(-1, 6) // 4
    if len(leaves) % 4 or len(indices) != len(leaves) // 4 * 6 or (cards != cards[:, :1]).any():
        sys.exit(f"{model}: its leaves aren't flat cards of four corners (or are cut already)")
    leaves, indices, left = cut(leaves, indices, alpha)
    parts[0] = (leaves, indices)
    with open(to, "wb") as f:
        f.write(data[:28])
        for vertices, indices in parts:
            if len(vertices) > 65535:
                sys.exit(f"{model}: too many corners")
            f.write(struct.pack("<2I", len(vertices), len(indices)))
            f.write(vertices.astype("<f4").tobytes() + indices.astype("<u2").tobytes())
    print(f"{model}: {100 * left:.0f} % of its cards left, {len(parts[0][1]) // 3} triangles of leaves")


if __name__ == "__main__":
    main(*sys.argv[1:])
