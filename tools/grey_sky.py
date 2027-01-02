#!/usr/bin/env python3
"""The race track's sky, and the light it gives: grey_sky.py SKY.hdr OUT

From an overcast photograph: its clouds with more contrast, as bright as the game wants them, turned
by TURN. `grey_sky.webp` holds the light from HELD[0] to HELD[1] in even steps of its logarithm, 90 degrees up
at the top, finer towards the horizon, as
game/src/look/sky.wesl reads it. The two cubes are what shining and dull things mirror of it."""
import sys

import cv2
import numpy as np
from PIL import Image

# Degrees to the right of north (-z) at which the middle of the photograph lies: so the brightest gap in
# the clouds stands ahead at the start, and is mirrored by the straight.
TURN = -121.0
# How bright it is, from 5 to 45 degrees up: a dark one in twenty, the middle, and one in a hundred.
DARK, MIDDLE, WHITE = 0.42, 0.92, 1.9
# What an even grey sky looks like: a little blue.
TINT = np.array([0.90, 1.0, 1.13])
# The weather dims what things mirror by this much: `sky.intensity` in game/src/look/weather.rs.
INTENSITY = 0.8
# Dull things get this much more light than the clouds seem to give: clouds that bright would be white in
# the picture. Measured beside Project Endurance: grass, rail and walls lacked 1.6 to 2.3 times.
GIVEN = 1.5
# The darkest and the brightest of the picture; sky.wesl has them too. The game shows the clouds with more
# contrast than they have here, so each step has to be small, and a tight file shows its squares.
HELD = 0.42, 3.2


# How much brighter it gets down to the horizon: twice and a half as bright.
LOW = 1.4


# Where the sun stands behind the clouds, degrees to the right of north and up. What mirrors the sky
# has it that much brighter there: it glitters on the wet road and lies on a car's roof.
SUN, GLOW = (-35.0, 42.0), 1.6


def graded(sky):
    """The photograph's light in the game's units."""
    band = sky[int(len(sky) * 45 / 180) : int(len(sky) * 85 / 180)]
    sky = sky / band.mean((0, 1))
    light = np.maximum(sky.mean(2, keepdims=True), 1e-4)
    low, mid, high = np.percentile(light[int(len(sky) * 45 / 180) : int(len(sky) * 85 / 180)], [5, 50, 99])
    at, to = np.log([low / 8, low, mid, high, high * 8]), np.log([DARK * 0.5, DARK, MIDDLE, WHITE, WHITE * 1.5])
    want = np.exp(np.interp(np.log(light), at, to))
    # The clouds keep some of their own colours, no sunset.
    colour = 1 + (sky / light - 1) * 0.35
    # Towards the horizon one looks through ever more bright rain. Measured beside Project Endurance.
    up = np.radians(90 - (np.arange(len(sky)) + 0.5) / len(sky) * 180)[:, None, None]
    low = 1 + LOW * np.exp(-((np.maximum(up, 0) / 0.25) ** 2))
    return colour * want * TINT * low


def looked(sky, az, el):
    """`az` and `el` in degrees."""
    x = ((az - TURN) / 360 + 0.5) % 1 * sky.shape[1] - 0.5
    y = (90 - np.maximum(el, 0.3)) / 180 * sky.shape[0] - 0.5
    wide = np.concatenate([sky, sky[:, :2]], 1)
    return cv2.remap(wide, x.astype("f4") % sky.shape[1], y.astype("f4"), cv2.INTER_LINEAR)


def faces(side):
    v, u = (np.mgrid[0:side, 0:side] + 0.5) / side * 2 - 1
    o = np.ones_like(u)
    six = [(o, -v, -u), (-o, -v, u), (u, o, v), (u, -o, -v), (u, -v, o), (-u, -v, -o)]
    way = np.stack([np.stack(one, -1) for one in six])
    way /= np.linalg.norm(way, axis=-1, keepdims=True)
    # Bevy's cubes are mirrored.
    way[..., 2] *= -1
    return way


def cubes(sky, out):
    n = 30
    y, x = np.mgrid[0 : n * 2, 0 : n * 4]
    az, el = (x + 0.5) / (n * 4) * 360 - 180, 90 - (y + 0.5) / (n * 2) * 180
    small = cv2.resize(sky.astype("f4"), (512, 256), interpolation=cv2.INTER_AREA)
    light = looked(small, az, el)
    low = looked(small, az, np.full_like(el, 2.0)).mean((0, 1))
    # Under the horizon: wet asphalt and grass.
    light = np.where((el < 0)[..., None], low * 0.16, light) / INTENSITY
    a, e = np.radians(az), np.radians(el)
    ways = np.stack([np.sin(a) * np.cos(e), np.sin(e), -np.cos(a) * np.cos(e)], -1).reshape(-1, 3)
    az_, el_ = np.radians(SUN)
    sun = np.array([np.sin(az_) * np.cos(el_), np.sin(el_), -np.cos(az_) * np.cos(el_)])
    light, large = light.reshape(-1, 3), np.cos(e).ravel()
    light = light * (1 + GLOW * np.maximum(ways @ sun, 0) ** 40)[:, None]

    def blurred(side, power):
        to = faces(side).reshape(-1, 3)
        all_ = np.zeros_like(to)
        for i in range(0, len(to), 512):
            near = np.maximum(to[i : i + 512] @ ways.T, 0) ** power * large
            all_[i : i + 512] = near @ light / near.sum(1, keepdims=True)
        return all_.reshape(6, side, side, 3)

    def write(sizes, name):
        with open(f"{out}/grey_{name}", "wb") as file:
            for face in range(6):
                for one in sizes:
                    file.write(np.dstack([one[face], np.ones(one.shape[1:3])]).astype("<f2").tobytes())

    write([blurred(8, 1) * GIVEN], "sky_diffuse.bin")
    rough = [max((i / 6) ** 2, 0.02) for i in range(7)]
    write([blurred(64 >> i, min(2 / r**2 - 2, 1500) + 1e-3) for i, r in enumerate(rough)], "sky_specular.bin")


def main():
    source, out = sys.argv[1:3]
    sky = graded(cv2.imread(source, -1)[..., ::-1].astype("f8"))
    w, h = 4096, 640
    el = 90 * (1 - (np.arange(h) + 0.5) / h) ** 1.4
    az = (np.arange(w) + 0.5) / w * 360 - 180
    seen = looked(sky.astype("f4"), *np.meshgrid(az, el))
    held = np.clip(np.log(seen / HELD[0]) / np.log(HELD[1] / HELD[0]), 0, 1)
    Image.fromarray((held * 255 + 0.5).astype("u1")).save(f"{out}/grey_sky.webp", quality=90, method=6)
    cubes(sky, out)
    for name, a, b in [("horizon, 1 to 4 degrees", 1, 4), ("low, 10", 8, 12), ("high, 60 and up", 60, 90)]:
        print(name, seen[(el > a) & (el < b)].mean((0, 1)).round(3))


main()
