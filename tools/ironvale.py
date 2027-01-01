#!/usr/bin/env python3
"""Packs the Ironvale GT 1969 by TimBorozdin (CC-BY 4.0) for the game, as car.py does CarConcept.

    python3 tools/ironvale.py Ironvale_GT_1969_fix1_jpg.glb game/assets/car/ironvale.bin

Its pictures have one even colour for each part, so no pictures are needed: each face takes its
colour, its roughness and its shade from them, and becomes paint, chrome, glass or matte."""
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from car import CARPET, CLOTH, LEATHER, PLASTIC, RUBBER, STEEL, Model, fewer, pane, write

WHEELBASE, AXLE = 2.55, 1.4
SCALE = WHEELBASE / (2 * AXLE)
# The right rear wheel stands for all four. This is where its middle is.
WHEEL, HUB = "_RR", (0.795, 0.3434, 1.4)
WHEEL_PARTS = ("Tire", "Rim", "Spoke", "Hub", "Lug", "Nut_seat", "Sidewall", "Wheel_bead", "Drum", "Disc", "Caliper", "Rotor")
# What the matte parts are made of, by their names.
STUFF = [
    (("Tire", "Sidewall", "Seal", "Blade", "Lamp_gasket", "Interior_welt"), RUBBER),
    (("Carpet", "Floor_mat", "Luggage", "Boot_", "Package", "Axle_shelf", "Squab"), CARPET),
    (("Headliner", "Belt_web", "Lap_strap", "Rear_belt"), CLOTH),
    (("Seat_", "Rear_seat", "Rear_back", "Backrest", "Headrest", "Door_card", "Door_insert", "Door_flute", "Armrest", "Rear_arm",
      "Quarter_trim", "Console", "Rear_median", "Rear_center"), LEATHER),
    (("Dash", "Binnacle", "Brow", "Fascia", "Glove", "Column", "Door_cap", "Quarter_cap", "Pad", "Lower_pad"), PLASTIC),
]


def linear(colour):
    colour = np.asarray(colour) / 255.0
    return np.where(colour < 0.04045, colour / 12.92, ((colour + 0.055) / 1.055) ** 2.4)


class Pictures:
    """Colour with how clear it is, shade with roughness and metal, and where the clear coat is."""

    def __init__(self, model):
        self.of = {}
        for material in model.tree["materials"]:
            pbr = material["pbrMetallicRoughness"]
            coat = material["extensions"]["KHR_materials_clearcoat"]["clearcoatTexture"]
            which = (pbr["baseColorTexture"], pbr["metallicRoughnessTexture"], coat)
            self.of[material["name"]] = [np.asarray(model.picture(one["index"]).convert("RGBA")) for one in which]

    def at(self, material, uv):
        found = []
        for picture in self.of[material]:
            high, wide = picture.shape[:2]
            u, v = (uv % 1.0).T
            found.append(picture[(v * high).astype(int).clip(0, high - 1), (u * wide).astype(int).clip(0, wide - 1)].astype(float))
        return found


def kinds(colours):
    """Groups of faces with nearly one colour, the largest first."""
    left = np.arange(len(colours))
    while len(left):
        middle = np.median(colours[left], axis=0)
        near = np.abs(colours[left] - middle).max(1) < 48
        if near.sum() < 0.2 * len(left):
            near = np.abs(colours[left] - colours[left[0]]).max(1) < 48
        yield left[near]
        left = left[~near]


def points(at, faces, apart):
    """Spots all over some triangles, and whose they are."""
    a, b, c = (at[faces[:, i]] for i in range(3))
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
    many = np.ceil(area / apart**2).astype(int).clip(1)
    which = np.repeat(np.arange(len(faces)), many)
    u, v = np.random.default_rng(1).random((2, len(which)))
    u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
    return a[which] + (b - a)[which] * u[:, None] + (c - a)[which] * v[:, None], which


def seen(at, faces, clear, views=90, pixel=0.013):
    """Which triangles anybody outside can see, through the windows too."""
    spots, whose = points(at, faces[~clear], pixel * 0.75)
    spots = spots.astype(np.float32)

    def view(i):
        # Evenly over the upper half of a ball, and a little below.
        high, turn = -0.12 + 1.12 * (i + 0.5) / views, i * 2.39996
        flat = np.sqrt(max(0.0, 1 - high * high))
        back = np.array([flat * np.cos(turn), high, flat * np.sin(turn)], np.float32)
        right = np.cross(np.array([0, 1, 0], np.float32), back)
        right /= np.linalg.norm(right)
        x, y = (((spots @ way) / pixel).astype(np.int32) + 300 for way in (right, np.cross(back, right)))
        spot, far = y * 600 + x, spots @ back
        nearest = np.full(600 * 600, -9.0, np.float32)
        order = np.argsort(far)
        nearest[spot[order]] = far[order]
        # Nearly the nearest is good enough, or small triangles would fall through.
        return np.unique(whose[far > nearest[spot] - 0.01])

    with ThreadPoolExecutor(3) as several:
        hit = np.concatenate(list(several.map(view, range(views))))
    every = np.ones(len(faces), bool)
    every[~clear] = np.bincount(hit, minlength=(~clear).sum()) > 0
    return every


def shade(pictures, part, smooth=6):
    """How open each corner is. It's looked up a little inside its faces, as the edge of a patch in the
    picture has some of the dark between the patches, and then evened out along the surface."""
    faces, uv = part["faces"], part["uv"]
    inside = uv[faces] * 0.7 + uv[faces].mean(1, keepdims=True) * 0.3
    found = pictures.at(part["material"]["name"], inside.reshape(-1, 2))[1][:, 0] / 255.0
    spots, to = np.unique(np.round(part["at"], 4), axis=0, return_inverse=True)
    corners = to.reshape(-1)[faces]
    count = np.bincount(corners.reshape(-1), minlength=len(spots)).clip(1)
    open_ = np.bincount(corners.reshape(-1), found, len(spots)) / count
    for _ in range(smooth):
        open_ = np.bincount(corners.reshape(-1), np.repeat(open_[corners].mean(1), 3), len(spots)) / count
    return open_[to.reshape(-1)]


def look(name, material, colour, rough, metal, coat):
    """Which mesh, in which colour, and what it's made of."""
    if material == "MI_IV_Signal_LOD0":
        return ("amber" if name.startswith("Side_marker_F") else "bulbs"), (1.0, 1.0, 1.0), 0
    if material == "MI_IV_Headlens_LOD0":
        return "lens", (1.0, 1.0, 1.0), 0
    if material == "MI_IV_Body_LOD0" and coat > 128:
        return "paint", (1.0, 1.0, 1.0), 0
    colour = tuple(linear(np.round(colour / 6) * 6))
    if metal > 150:
        return ("chrome", colour, 0) if rough < 90 else ("matte", colour, STEEL)
    return "matte", colour, next((stuff for starts, stuff in STUFF if name.startswith(starts)), 0)


def is_wheel(name):
    return name.startswith(WHEEL_PARTS) and name[-3:] in ("_FL", "_FR", "_RL", "_RR")


def placed(part, wheel):
    """It looks along +X, and we drive along -Z."""
    turned = lambda of: np.column_stack([of[:, 2], of[:, 1], -of[:, 0]])
    return (turned(part["at"]) - (HUB if wheel else (0, 0, 0))) * SCALE, turned(part["normals"])


def keep(name, mesh, count):
    """How much of its triangles a part keeps. Small ones with many are far too fine."""
    if mesh == "paint":
        return 0.6
    if mesh == "glass":
        return 0.35
    return 0.25 if count > 600 else 0.45


def convert(model):
    meshes = {name: [] for name in ("paint", "chrome", "matte", "glass", "lens", "bulbs", "amber", "tyre", "rim")}
    pictures = Pictures(model)
    parts = []
    for part in model.parts:
        name = part["path"].rsplit("/", 1)[1]
        wheel = is_wheel(name)
        if not wheel or name.endswith(WHEEL):
            parts.append((name, wheel, part, *placed(part, wheel)))
    body = [p for p in parts if not p[1]]
    first = np.cumsum([0] + [len(p[3]) for p in body])
    at = np.concatenate([p[3] for p in body])
    faces = np.concatenate([p[2]["faces"] + f for p, f in zip(body, first)])
    clear = np.concatenate([np.full(len(p[2]["faces"]), "Glass" in p[2]["material"]["name"]) for p in body])
    shown = seen(at, faces, clear)
    print(f"{shown.sum()} of {len(faces)} triangles can be seen")
    start = 0
    for name, wheel, part, at, normals in parts:
        faces, material = part["faces"], part["material"]["name"]
        if not wheel:
            faces, start = faces[shown[start : start + len(faces)]], start + len(faces)
        if not len(faces):
            continue
        if "Glass" in material:
            thin = fewer(at, normals, faces, np.ones(len(at)), keep(name, "glass", len(faces)))
            meshes["glass"].append((*thin[:3], pane(at), None))
            continue
        colour, orm, coat = pictures.at(material, part["uv"][faces].mean(1))
        # What the artist painted is for a lamp from everywhere. In the cabin there's less of it.
        open_ = shade(pictures, part)
        if "Body" in material:
            # Most of what paint shows is the sky in its clear coat.
            open_ = 1 - 0.55 * (1 - open_)
        if "Cabin" in material:
            open_ = open_ * 0.6
        for group in kinds(np.column_stack([colour[:, :3], coat[:, :1]])):
            median = lambda of: np.median(of[group], axis=0)
            mesh, tint, stuff = look(name, material, median(colour)[:3], *median(orm)[1:3], median(coat)[0])
            used, some = np.unique(faces[group], return_inverse=True)
            piece = (at[used], normals[used], some.reshape(-1, 3), open_[used])
            *piece, thin = fewer(*piece, keep(name, mesh, len(group)))
            mesh = ("rim" if mesh == "chrome" else "tyre") if wheel else mesh
            meshes[mesh].append((*piece, (*tint, 1.0 + 2.0 * stuff), thin))
    return meshes


def few_looks(meshes):
    """Pieces that look the same become one: the format has room for 256 of them in a mesh."""
    for name, pieces in meshes.items():
        same = {}
        for piece in pieces:
            same.setdefault(tuple(np.round(piece[3], 4)), []).append(piece)
        meshes[name] = []
        for look_, group in same.items():
            first = np.cumsum([0] + [len(p[0]) for p in group])
            meshes[name].append((
                np.concatenate([p[0] for p in group]), np.concatenate([p[1] for p in group]),
                np.concatenate([p[2] + f for p, f in zip(group, first)]), look_,
                None if group[0][4] is None else np.concatenate([p[4] for p in group])))
        print(f"{name}: {len(meshes[name])} looks")
    return meshes


if __name__ == "__main__":
    write(few_looks(convert(Model(sys.argv[1]))), sys.argv[2])
