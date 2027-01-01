"""Keeps the Ironvale's metal calm: where the sky and the woods run over a car in long, even lines, one
takes it for real. `tools/zebra.py` shows how calm it is. Used by ironvale.py."""
import numpy as np
from scipy.interpolate import LinearNDInterpolator

# The part of the bonnet that gets a new surface, and how wide the seam to the old one is, metres.
WIDE, FRONT, REAR, SEAM = 0.50, -1.97, -0.72, 0.10


def ramp(t):
    """0 to 1 without a corner at either end, and how steep."""
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t), 6 * t * (1 - t)


def terms(x, z):
    """A low crown: even to both sides, and of few terms, so that it can't ripple. With both slopes."""
    z = z + 1.35
    across = [(x**k, k * x ** max(k - 1, 0)) for k in (0, 2, 4)]
    along = [(z**k, k * z ** max(k - 1, 0)) for k in range(5)]
    return [np.column_stack([a[i] * b[j] for a in across for b in along]) for i, j in ((0, 0), (1, 0), (0, 1))]


class Bonnet:
    """The artist's has two humps that swell and fade, and what it mirrors swims over them. This one
    runs through its middle and its edges only."""

    def __init__(self, at, normals, faces):
        top = np.unique(faces[normals[faces].mean(1)[:, 1] > 0.5])
        x, y, z = at[top].T
        self.old = LinearNDInterpolator(np.column_stack([x, z]), y)
        on = ((np.abs(x) < 0.04) | (np.abs(x) > 0.43)) & (np.abs(x) < WIDE) & (z > FRONT + 0.05) & (z < REAR - 0.05)
        self.crown = np.linalg.lstsq(terms(x[on], z[on])[0], y[on], rcond=None)[0]
        left = np.abs(terms(x[on], z[on])[0] @ self.crown - y[on])
        print(f"bonnet: the new surface is {left.max() * 1000:.1f} mm at most from what it runs through")

    def calm(self, at, normals):
        at, normals = at.copy(), normals.copy()
        x, y, z = at.T
        on = (np.abs(x) < WIDE) & (z > FRONT) & (z < REAR) & (y > 0.68) & (np.abs(normals[:, 1]) > 0.3)
        x, y, z = at[on].T
        old = self.old(x, z)
        new, across, along = (of @ self.crown for of in terms(x, z))
        (a, da), (b, db), (c, dc) = ramp((WIDE - np.abs(x)) / SEAM), ramp((z - FRONT) / SEAM), ramp((REAR - z) / SEAM)
        share, drop = a * b * c, new - old
        nx, ny, nz = normals[on].T
        # How the height changes with x and z, before and after.
        was = -nx / ny, -nz / ny
        slope = (share * across + (1 - share) * was[0] - np.sign(x) * da / SEAM * b * c * drop,
                 share * along + (1 - share) * was[1] + (db * c - dc * b) / SEAM * a * drop)
        # Both sheets go down by the same.
        at[on, 1] = y + share * drop
        now = np.column_stack([-slope[0], np.ones_like(ny), -slope[1]]) * np.sign(ny)[:, None]
        normals[on] = now / np.linalg.norm(now, axis=1)[:, None]
        return at, normals


def outline(at, normals, faces, steps=180):
    """The edge of a door seen from its side, from its belt down and up again: where, and which way is out."""
    side = np.sign(at[:, 0].mean())
    flat = faces[(normals[faces].mean(1)[:, 0] * side > 0.6)]
    spots = at[flat].reshape(-1, 3)
    # Along the edges of its triangles too, or a long one would cut a corner.
    ends = at[flat[:, [0, 1, 1, 2, 2, 0]]].reshape(-1, 2, 3)
    spots = np.concatenate([ends[:, 0] * (1 - t) + ends[:, 1] * t for t in np.linspace(0, 1, 12)])
    middle = (spots.min(0) + spots.max(0)) / 2
    y, z = (spots - middle)[:, 1:].T
    turn, out = np.arctan2(z, -y), np.hypot(y, z)
    path = []
    for one in np.linspace(-np.pi, np.pi, steps, endpoint=False):
        near = np.flatnonzero(np.abs((turn - one + np.pi) % (2 * np.pi) - np.pi) < 0.02)
        if not len(near):
            continue
        rim = near[out[near].argmax()]
        # The sheet turns in at its very edge: as high as it is just before.
        flush = near[out[near] > out[rim] - 0.012]
        path.append([side * np.abs(spots[flush, 0]).max(), *(middle[1:] + out[rim] * np.array([-np.cos(one), np.sin(one)]))])
    path = np.array(path)
    path = path[path[:, 1] < BELT]
    along = np.gradient(path[:, 1:], axis=0)
    along /= np.linalg.norm(along, axis=1)[:, None]
    away = np.column_stack([np.zeros(len(path)), -along[:, 1], along[:, 0]])
    inwards = (away[:, 1:] * (path - middle)[:, 1:]).sum(1) < 0
    away[inwards] *= -1
    return path, away, side


# Where a door ends and its window begins; how wide its joint is, and how far it stands out, metres.
BELT, GAP, PROUD = 0.735, 0.0045, 0.0008


def joint(at, normals, faces):
    """The dark line round a door. The gap is there without it, but from some metres away it's thinner
    than a pixel and breaks into dots. This has normals across it, and the shader widens it along them."""
    path, away, side = outline(at, normals, faces)
    path = path + away * GAP / 2 + [side * PROUD, 0, 0]
    n, i = len(path), np.arange(len(path) - 1)
    faces = np.concatenate([np.column_stack([i, i + 1, i + n]), np.column_stack([i + 1, i + n + 1, i + n])])
    line = np.concatenate([path - away * GAP / 2, path + away * GAP / 2])
    a, b, c = (line[faces[:, k]] for k in range(3))
    back = np.cross(b - a, c - a)[:, 0] * side < 0
    faces[back] = faces[back][:, ::-1]
    return line, np.concatenate([-away, away]), faces
