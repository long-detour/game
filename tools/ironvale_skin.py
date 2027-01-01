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
