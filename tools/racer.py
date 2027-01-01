"""Packs the race car: python tools/racer.py race-car-01.glb NAME. Makes what tools/painted.py makes, in
the same order, and paints over the names of real makes and races on it. See docs/car.md."""
import sys

import numpy as np
from car import Model, pane, write
from ironvale import seen
from painted import WHEELBASE, WHITE, fewer, on_sheet, taken, windows, within
from PIL import Image, ImageFilter

# The sheet, in pixels, and where each of the car's own pictures is on it: left, top, side.
SHEET = (3072, 3072)
TILES = {"BODY": (0, 0, 2048), "CHASSIS": (2048, 0, 1024), "INTERIOR": (2048, 1024, 1024), "WHEEL": (0, 2048, 1024),
         "TIRE": (1024, 2048, 1024), "GLASS": (2048, 2048, 1024)}
# How much of its triangles each keeps.
KEEPS = {"BODY": 0.42, "CHASSIS": 0.3, "INTERIOR": 0.05, "GLASS": 0.2, "WHEEL": 0.11, "TIRE": 1}
# Its own glass and lamps, by name. The rest of what has the glass's picture is frames and reflectors.
PANES = ("WindScreen", "SideWindow", "RearWindow", "HeadlightCover")
LAMPS = {"HeadLightGlass": "lens", "RedTailLight": "bulbs", "LED": "bulbs"}
# Names of others: where, on a picture 2048 wide (left, top, right, bottom), and the ground they're on.
NAMES = {"BODY": [((650, 228, 790, 272), (35, 31, 32)), ((1288, 826, 1324, 958), (35, 31, 32)), ((1778, 1494, 1818, 1630), (35, 31, 32))],
         "GLASS": [((930, 1160, 1040, 1830), (0, 0, 0))],
         "TIRE": [((240, 1610, 1740, 1800), (15, 15, 15))]}
# Its maker painted it light green. Ours is a dark petrol blue, and its number stands on white.
PAINT, BOARD = np.array([14, 44, 62]), np.array([222, 222, 214])
BOARDS = [(650, 225, 795, 375), (1280, 305, 1415, 390), (1250, 822, 1326, 960), (1676, 1488, 1820, 1634)]
# Whoever drives has their eyes here.
EYE = np.array([-0.35, 0.87, 0.25])


def kind(part):
    return part["material"]["name"]


def unnamed(picture, which):
    """Without the names. On the body their ground has no straight edges: what's green or black round it stays."""
    of = np.asarray(picture.convert("RGB")).copy()
    for (left, top, right, bottom), ground in NAMES.get(which, ()):
        spot = of[top:bottom, left:right]
        green = (spot[..., 1].astype(int) - spot[..., 0] > 40) & (spot[..., 1].astype(int) - spot[..., 2] > 40)
        bright = Image.fromarray((spot.max(2) > 12).astype(np.uint8) * 255)
        # Closed, as each letter has a dark line round it.
        bright = np.asarray(bright.filter(ImageFilter.MaxFilter(7)).filter(ImageFilter.MinFilter(7))) > 0
        spot[bright & ~green if which == "BODY" else ...] = ground
    return Image.fromarray(of)


def repainted(picture):
    """What's green on the body gets our colours, as light or dark as it was."""
    of = np.asarray(picture).astype(float)
    light = of[..., 1] / 195
    green = ((of[..., 1] - of[..., 2]) / of[..., 1].clip(20) * 4).clip(0, 1) * (of[..., 1] > of[..., 0])
    to = np.broadcast_to(PAINT, of.shape).copy()
    for left, top, right, bottom in BOARDS:
        to[top:bottom, left:right] = BOARD
    return Image.fromarray((of + (to * light[..., None] - of) * green[..., None]).clip(0, 255).astype(np.uint8))


def sheets(model, name):
    """All its pictures on one sheet. Gloss and metal need less detail than colour."""
    materials = {m["name"]: m["pbrMetallicRoughness"] for m in model.tree["materials"]}
    for ending, texture, share in (("", "baseColorTexture", 1), ("_orm", "metallicRoughnessTexture", 2)):
        sheet = Image.new("RGB", [side // share for side in SHEET])
        for which, (left, top, side) in TILES.items():
            picture = model.picture(materials[which][texture]["index"])
            picture = picture.convert("RGB") if ending else unnamed(picture, which)
            if which == "BODY" and not ending:
                picture = repainted(picture)
            sheet.paste(picture.resize([side // share] * 2, Image.LANCZOS), (left // share, top // share))
        sheet.save(f"{name}{ending}.webp", quality=84, method=6)


def placed(parts):
    """In our frame, where it drives along -Z, with its axles where ours are."""
    ends = [p["at"][:, 2].min() / 2 + p["at"][:, 2].max() / 2 for p in parts if kind(p) == "TIRE"]
    scale = WHEELBASE / (max(ends) - min(ends))
    for part in parts:
        part["at"] = (part["at"] - [0, 0, (max(ends) + min(ends)) / 2]) * [-1, 1, -1] * scale
        part["normals"] = part["normals"] * [-1, 1, -1]
        part["name"] = part["path"].split("/")[-2]


def piece(part, which, keep, middle=(0, 0, 0)):
    at, normals, uv, faces = taken(part["faces"][which], part["at"] - middle, part["normals"], part["uv"])
    if keep < 1:
        at, normals, uv, faces = fewer(at, normals, uv, faces, keep)
    return at, normals, faces, WHITE, None, on_sheet(uv, faces, kind(part), TILES, SHEET)


def wheels(parts, meshes):
    """One wheel of each axle, the right one, round its own middle."""
    for end, name in ((-1, "tyre"), (1, "rear tyre")):
        own = [p for p in parts if p["at"][:, 0].mean() > 0 and p["at"][:, 2].mean() * end > 0]
        tyre = next(p["at"] for p in own if kind(p) == "TIRE")
        middle = (tyre.min(0) + tyre.max(0)) / 2
        print(f"{name}: {middle.round(3)} metres, {np.ptp(tyre, axis=0).round(3)} large")
        for part in own:
            meshes[name].append(piece(part, slice(None), KEEPS[kind(part)], middle))


def convert(model):
    parts = model.parts
    placed(parts)
    meshes = {name: [] for name in ("paint", "chrome", "matte", "glass", "lens", "bulbs", "amber", "tyre", "rim", "rear tyre", "steering")}
    wheels([p for p in parts if kind(p) in ("TIRE", "WHEEL")], meshes)
    still = [p for p in parts if kind(p) not in ("TIRE", "WHEEL")]
    clear = lambda part: any(name in part["name"] for name in PANES)
    first = np.cumsum([0] + [len(p["at"]) for p in still])
    whole = (np.concatenate([p["at"] for p in still]), np.concatenate([p["faces"] + f for p, f in zip(still, first)]),
             np.concatenate([np.full(len(p["faces"]), clear(p)) for p in still]))
    hit = seen(*whole) | within(*whole, eye=EYE)
    print(f"{len(hit)} triangles without the wheels, {hit.sum()} of them seen")
    for part, which in zip(still, np.split(hit, np.cumsum([len(p["faces"]) for p in still])[:-1])):
        lamp = next((to for name, to in LAMPS.items() if name in part["name"]), None)
        if clear(part):
            for at, normals, faces in windows(part):
                meshes["glass"].append((at, normals, faces, pane(at), None, np.zeros((len(at), 2))))
        elif which.any():
            name = lamp or ("paint" if kind(part) == "BODY" else "matte")
            meshes[name].append(piece(part, which, KEEPS[kind(part)]))
            print(f"  {part['name']}: {len(part['faces'])}, seen {which.sum()}, now {len(meshes[name][-1][2])}")
    return meshes


if __name__ == "__main__":
    car = Model(sys.argv[1])
    sheets(car, sys.argv[2])
    meshes = convert(car)
    write(meshes, f"{sys.argv[2]}.bin")
    with open(f"{sys.argv[2]}.bin", "ab") as file:
        for pieces in meshes.values():
            file.writelines(np.round(piece[5].clip(0, 1) * 65535).astype("<u2").tobytes() for piece in pieces)
