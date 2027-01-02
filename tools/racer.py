"""Packs the race car: python tools/racer.py race-car-01.glb NAME. Makes what tools/painted.py makes, in
the same order, and paints over the names of real makes and races on it. See docs/car.md."""
import sys

import livery
import numpy as np
from car import Model, pane, write
from ironvale import seen
from painted import BAYS, OPENS, WHEELBASE, WHITE, fewer, on_sheet, taken, windows, within
from PIL import Image, ImageDraw, ImageFilter, ImageFont

# The sheet, in pixels, and where each of the car's own pictures is on it: left, top, side.
SHEET = (3072, 3072)
TILES = {"BODY": (0, 0, 2048), "CHASSIS": (2048, 0, 1024), "INTERIOR": (2048, 1024, 1024), "WHEEL": (0, 2048, 1024),
         "TIRE": (1024, 2048, 1024), "GLASS": (2048, 2048, 1024)}
# How much of its triangles each keeps.
KEEPS = {"BODY": 0.42, "CHASSIS": 0.3, "INTERIOR": 0.05, "GLASS": 0.2, "WHEEL": 0.11, "TIRE": 1}
# Its own glass and lamps, by name. The rest of what has the glass's picture is frames and reflectors.
PANES = ("WindScreen", "SideWindow", "RearWindow", "HeadlightCover")
LAMPS = {"HeadLightGlass": "lens", "HeadLightChrome": "chrome", "RedTailLight": "bulbs", "LED": "bulbs"}
# Our own, for it is seen from behind most of the time: a bar beside each tail lamp, twice, and the lamp for rain. Middle, size.
# The third number is how bright: a lamp for rain as bright as the others is all one sees.
BARS = [((side * 0.385, high, 2.034), (0.26, 0.022, 0.008), 1.0) for side in (-1, 1) for high in (0.58, 0.64)] + [((0, 0.42, 2.246), (0.07, 0.045, 0.012), 0.33)]
# Names of others: where, on a picture 2048 wide (left, top, right, bottom), and the ground they're on.
NAMES = {"BODY": [((650, 228, 790, 272), (35, 31, 32)), ((1288, 826, 1324, 958), (35, 31, 32)), ((1778, 1494, 1818, 1630), (35, 31, 32))],
         "GLASS": [((930, 1160, 1040, 1830), (0, 0, 0))],
         "TIRE": [((240, 1610, 1740, 1800), (15, 15, 15))]}
# Its maker painted it light green and black. Ours is blue and graphite, both with metal in them as that shows
# the clouds; its number stands on white. Metal alone is black beside a dark wall, and a colour alone looks like plastic.
PAINT, DARK, BOARD = np.array([72, 122, 160]), np.array([126, 130, 138]), np.array([222, 222, 214])
METAL, ROUGH = 0.65, 0.2
# What we write on it, on a picture 2048 wide: the words, their middle, how high, how far turned, and the colour.
ORANGE, PALE = (255, 120, 24), (236, 232, 222)
WORDS = {"BODY": [("DETOUR", (722, 251), 26, -4, PALE), ("DETOUR", (1799, 1562), 26, -94, PALE), ("MARROWBY", (735, 393), 33, 0, ORANGE),
                  ("MARROWBY", (1656, 1560), 33, -90, ORANGE)],
         "GLASS": [("LONG DETOUR", (985, 1495), 78, 90, ORANGE)],
         "TIRE": [("DETOUR", (410, 1705), 96, 0, PALE), ("QUILLMARE", (1440, 1705), 96, 0, PALE)]}
# And where we say by metres: along the side and high, or right of the middle and high. Then how tall the letters are.
SIDES = [("QUILLMARE", (1.86, 0.575), 0.042, PALE)]
BEHIND = [("MARROWBY", (-0.57, 0.405), 0.034, ORANGE), ("QUILLMARE", (0.57, 0.405), 0.034, PALE)]
FONT = "/usr/share/fonts/truetype/liberation/LiberationSans-BoldItalic.ttf"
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


def was_black(of):
    """Where the body was painted black. Within it, shading drawn into the picture goes too, as it comes out in specks."""
    black = of.max(2) < 14
    near = np.asarray(Image.fromarray(black.astype(np.uint8) * 255).filter(ImageFilter.BoxBlur(24))) > 90
    plain = of.max(2).astype(int) - of.min(2) < 14
    return black | (near & plain & (of.max(2) < 75))


def is_painted(of):
    """Where it's green or was black, and that's paint."""
    of = of.astype(int)
    green = (of[..., 1] - of[..., 2] > 40) & (of[..., 1] >= of[..., 0])
    boards = np.zeros(of.shape[:2], bool)
    for left, top, right, bottom in BOARDS:
        boards[top:bottom, left:right] = True
    return livery.closed(green | was_black(of)) & ~boards, green, boards


def repainted(picture, at):
    """Our colours where it has paint, as light or dark as the green was. The number stands on white."""
    of = np.asarray(picture).astype(float)
    paint, green, boards = is_painted(of)
    light = np.where(livery.closed(~green, 5), 1.0, of[..., 1] / 195)
    out = livery.painted(of, paint, light, at, (PAINT, DARK, np.array(ORANGE)))
    out = livery.lettered(out, paint, at, FONT, SIDES, BEHIND)
    out = np.where((green & boards)[..., None], BOARD * (of[..., 1:2] / 195), out)
    return Image.fromarray(out.clip(0, 255).astype(np.uint8))


def metallic(rest, colour):
    """How open, rough and metallic the body is: where it has paint, that's ours."""
    of = np.asarray(rest).copy()
    painted, green, boards = is_painted(np.asarray(colour.convert("RGB")))
    painted |= green & boards
    of[painted, 1], of[painted, 2] = 255 * ROUGH, 255 * METAL
    return Image.fromarray(of)


def written(picture, which):
    """With our words on it."""
    for words, middle, high, turn, colour in WORDS.get(which, ()):
        font = ImageFont.truetype(FONT, high)
        left, top, right, bottom = font.getbbox(words)
        word = Image.new("L", (right - left + 8, bottom - top + 8))
        ImageDraw.Draw(word).text((4 - left, 4 - top), words, 255, font)
        word = word.rotate(turn, Image.BICUBIC, expand=True)
        picture.paste(colour, (middle[0] - word.width // 2, middle[1] - word.height // 2), word)
    return picture


def brakes(picture):
    """Its calipers are of a dull bronze; ours are yellow."""
    of = np.asarray(picture).astype(int)
    bronze = (of[..., 0] - of[..., 2] > 14) & (of[..., 0] > 60)
    yellow = np.array([245, 180, 10]) * (of.max(2, keepdims=True) / 165).clip(0, 1)
    return Image.fromarray(np.where(bronze[..., None], yellow, of).astype(np.uint8))


def lacquered(rest, colour):
    """The calipers are painted, not metal, and stand where one sees them through the wheel."""
    of, paint = np.asarray(rest).copy(), np.asarray(colour.convert("RGB")).astype(int)
    bronze = (paint[..., 0] - paint[..., 2] > 14) & (paint[..., 0] > 60)
    of[bronze] = (255, 90, 0)
    return Image.fromarray(of)


def carbon(picture, at, rest):
    """What's under its tail is nearly black, and lies in the dark: lighter and smoother, so that its edges catch light."""
    of, tail = np.asarray(picture).astype(float), livery.larger(at, picture.size[0])[..., 2] > 1.0
    # Metal stays as it is: in the second picture that's the blue.
    of[tail & ((of[..., 2] if rest else of.max(2)) < 110)] *= [1, 0.55, 1] if rest else 1.7
    return Image.fromarray(of.clip(0, 255).astype(np.uint8))


def sheets(model, name):
    """All its pictures on one sheet. Gloss and metal need less detail than colour."""
    at = {which: livery.spots([p for p in model.parts if kind(p) == which]) for which in ("BODY", "CHASSIS")}
    materials = {m["name"]: m["pbrMetallicRoughness"] for m in model.tree["materials"]}
    for ending, texture, share in (("", "baseColorTexture", 1), ("_orm", "metallicRoughnessTexture", 2)):
        sheet = Image.new("RGB", [side // share for side in SHEET])
        for which, (left, top, side) in TILES.items():
            picture = model.picture(materials[which][texture]["index"])
            picture = picture.convert("RGB") if ending else unnamed(picture, which)
            if which == "BODY":
                picture = metallic(picture, model.picture(materials[which]["baseColorTexture"]["index"])) if ending else repainted(picture, at["BODY"])
            if which == "CHASSIS":
                picture = carbon(picture, at["CHASSIS"], ending)
            if which == "WHEEL" and not ending:
                picture = brakes(picture)
            if which == "WHEEL" and ending:
                picture = lacquered(picture, model.picture(materials[which]["baseColorTexture"]["index"]))
            picture = picture if ending else written(picture, which)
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


def opened(part):
    """Its grilles are pictures with holes, which ours are not. They're dark plates, and go where lamps are behind them."""
    middle = part["at"][part["faces"]].mean(1)
    if "RearGrill" in part["name"]:
        return abs(middle[:, 0]) < 0.535
    return middle[:, 1] < 0.27 if part["name"].startswith("Body-Grille_") else np.ones(len(middle), bool)


def bar(middle, size, bright):
    """A lamp as a box."""
    at, normals = [], []
    for axis in range(3):
        for side in (-1, 1):
            a, b = np.eye(3)[(axis + 1) % 3], np.eye(3)[(axis + 2) % 3]
            way = np.eye(3)[axis] * side
            at += [(way + a * i + b * j * side) * np.array(size) / 2 + middle for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            normals += [way] * 4
    faces = np.concatenate([[[i, i + 1, i + 2], [i, i + 2, i + 3]] for i in range(0, 24, 4)])
    return np.array(at), np.array(normals), faces, WHITE, np.full(24, bright), np.zeros((24, 2))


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
    meshes = {name: [] for name in ("paint", "chrome", "matte", "glass", "lens", "bulbs", "amber", "tyre", "rim", "rear tyre", "steering", *OPENS, *BAYS)}
    wheels([p for p in parts if kind(p) in ("TIRE", "WHEEL")], meshes)
    still = [p for p in parts if kind(p) not in ("TIRE", "WHEEL")]
    clear = lambda part: any(name in part["name"] for name in PANES)
    first = np.cumsum([0] + [len(p["at"]) for p in still])
    whole = (np.concatenate([p["at"] for p in still]), np.concatenate([p["faces"] + f for p, f in zip(still, first)]),
             np.concatenate([np.full(len(p["faces"]), clear(p)) for p in still]))
    hit = seen(*whole) | within(*whole, eye=EYE)
    print(f"{len(hit)} triangles without the wheels, {hit.sum()} of them seen")
    meshes["bulbs"] += [bar(*one) for one in BARS]
    for part, which in zip(still, np.split(hit, np.cumsum([len(p["faces"]) for p in still])[:-1])):
        which = which & opened(part)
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
    placed(car.parts)
    sheets(car, sys.argv[2])
    meshes = convert(car)
    write(meshes, f"{sys.argv[2]}.bin")
    with open(f"{sys.argv[2]}.bin", "ab") as file:
        for pieces in meshes.values():
            file.writelines(np.round(piece[5].clip(0, 1) * 65535).astype("<u2").tobytes() for piece in pieces)
