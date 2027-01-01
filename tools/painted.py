"""Packs a car whose maker painted it: python tools/painted.py MODEL.glb NAME. Makes NAME.bin,
and NAME.webp and NAME_orm.webp, its pictures on one sheet each: colour, and how open, rough and
metallic. It's for dark_igorek's cars, which are all made in the same way. See docs/car.md."""
import sys

import dials
import fast_simplification
import numpy as np
from car import Model, pane, write
from ironvale import points, seen
from PIL import Image
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import cKDTree

WHEELBASE = 2.55
# The sheet, in pixels, and where each of the car's own pictures is on it: left, top, side.
SHEET = (3072, 2688)
TILES = {"body_two": (0, 0, 1536), "body_one": (1536, 0, 1536), "details_two": (0, 1536, 768), "details_one": (768, 1536, 768),
         "interior": (1536, 1536, 768), "wheels": (2304, 1536, 768)}
# The dials lie in the interior's picture, and there they'd be too small to read. So they're below all that once more, larger:
# what's taken (left, top, right, bottom, 0 to 1), and where it goes. Speed, then revolutions.
TILT = 0.265  # how far they lean back, radians
FACES = {(0.897, 0.746, 0.993, 0.842): (0, 2304, 384), (0.902, 0.544, 0.998, 0.640): (384, 2304, 384)}
# How much of its triangles each keeps. One looks at the body, and through dark glass at the cabin.
KEEPS = {"body_two": 0.45, "body_one": 0.4, "details_two": 0.35, "details_one": 0.25, "interior": 0.25, "wheels": 0.3}
# What opens, in the order of car_body/panels.rs, and what each is made of. Nothing opens at its tail.
PANELS = ("left door", "right door", "bonnet", "boot")
OPENS = [f"{panel} {mesh}" for panel in PANELS for mesh in ("paint", "matte", "chrome", "glass", "under")]
# What only shows when something is open.
BAYS = ["bay matte", "bay chrome"]
WHITE = (1.0, 1.0, 1.0, 1.0)
# Iron Howl's driver has their eyes here. Its steering wheel: its middle, and how far it leans, radians; and its dials. See seat.rs.
EYE = np.array([-0.3147, 1.0, -0.02])
WHEEL = np.array([-0.3147, 0.766, -0.416])
LEAN = np.radians(15)
# So much larger they get, and so far they come forward out of the dashboard, metres.
LARGER, FORWARD = 1.3, 0.006
DIALS = np.array([[-0.421, 0.727, -0.547], [-0.211, 0.727, -0.547]])


def kind(part):
    return part["material"]["name"].removesuffix("_mat")


def turned(of):
    """It looks along +X, and we drive along -Z."""
    return np.column_stack([of[:, 2], of[:, 1], -of[:, 0]])


def sheets(model, name):
    """All pictures of one kind beside each other. Gloss and metal need less detail than colour."""
    materials = {m["name"].removesuffix("_mat"): m["pbrMetallicRoughness"] for m in model.tree["materials"]}
    for ending, texture, share in (("", "baseColorTexture", 1), ("_orm", "metallicRoughnessTexture", 2)):
        sheet = Image.new("RGB", [side // share for side in SHEET])
        for which, (left, top, side) in TILES.items():
            picture = model.picture(materials[which][texture]["index"]).convert("RGB")
            sheet.paste(picture.resize([side // share] * 2, Image.LANCZOS), (left // share, top // share))
            for box, (left, top, side) in FACES.items() if which == "interior" else ():
                face = picture.crop([round(edge * picture.size[0]) for edge in box]).resize([side // share] * 2, Image.LANCZOS)
                if not ending:
                    face = dials.face(dials.TURNS if left else dials.SPEED, face)
                sheet.paste(face, (left // share, top // share))
        sheet.save(f"{name}{ending}.webp", quality=82, method=6)


def patches(uv, faces):
    """Which patch of the picture each corner belongs to: they're cut apart there."""
    spots, to = np.unique(np.round(uv, 5), axis=0, return_inverse=True)
    joined = to.reshape(-1)[faces]
    pairs = np.concatenate([joined[:, [0, 1]], joined[:, [1, 2]]])
    graph = coo_matrix((np.ones(len(pairs)), pairs.T), (len(spots), len(spots)))
    return connected_components(graph, directed=False)[1][to.reshape(-1)]


def spread(faces, at, apart=0.005):
    """Corners, and places between them: which triangle, and how much of each of its corners."""
    a, b, c = (at[faces[:, i]] for i in range(3))
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
    which = np.repeat(np.arange(len(faces)), np.ceil(area / apart**2 * 1.5).astype(int).clip(1, 4000))
    u, v = np.random.default_rng(1).random((2, len(which)))
    u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
    return np.concatenate([np.repeat(np.arange(len(faces)), 3), which]), np.concatenate([np.tile(np.eye(3), (len(faces), 1)), np.column_stack([1 - u - v, u, v])])


def fewer(at, normals, uv, faces, keep):
    """Fewer triangles, flat parts first. Each corner gets its normal and its place on the picture from
    the same place of the old surface, and all three of a triangle from one patch of the picture."""
    spots, to = np.unique(np.round(at, 5), axis=0, return_inverse=True)
    joined = to.reshape(-1)[faces]
    whole = (joined[:, 0] != joined[:, 1]) & (joined[:, 1] != joined[:, 2]) & (joined[:, 0] != joined[:, 2])
    if whole.sum() < 60:
        return at, normals, uv, faces
    out, tri = fast_simplification.simplify(spots.astype(np.float32), joined[whole].astype(np.int32), 1 - keep, agg=3)
    which, shares = spread(faces, at)
    of = lambda what: np.einsum("nk,nkd->nd", shares, what[faces[which]])
    old, facing, places, patch = of(at), of(normals), of(uv), patches(uv, faces)[faces[which, 0]]
    facing /= np.linalg.norm(facing, axis=1, keepdims=True).clip(1e-9)
    corners = out[tri]
    flat = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    flat /= np.linalg.norm(flat, axis=1, keepdims=True).clip(1e-12)
    # How far away it is, and how far its normal is turned.
    # Its middle and three places near its corners decide together which patch a triangle belongs to.
    tree, middle = cKDTree(np.hstack([old, facing * 0.014])), corners.mean(1)
    votes = [patch[tree.query(np.hstack([at_, flat * 0.014]))[1]] for at_ in (middle, *((middle + corners[:, i]) / 2 for i in range(3)))]
    votes = np.stack(votes, axis=1)
    most = (votes[:, :, None] == votes[:, None]).sum(2).argmax(1)
    own = votes[np.arange(len(votes)), most]
    apart = cKDTree(np.hstack([old, facing * 0.014, patch[:, None]]))
    spot = corners.reshape(-1, 3)
    best = apart.query(np.hstack([spot, np.repeat(flat, 3, axis=0) * 0.014, np.repeat(own, 3)[:, None]]))[1]
    key = np.column_stack([tri.reshape(-1), best])
    _, first, back = np.unique(key, axis=0, return_index=True, return_inverse=True)
    return spot[first], facing[best[first]], places[best[first]], back.reshape(-1, 3)


def on_sheet(uv, faces, tile, tiles=TILES, sheet=SHEET):
    """Places on the sheet, for those on one picture. Some patches lie in the next picture over."""
    left, top, side = tiles[tile]
    patch = patches(uv, faces)
    for axis in (0, 1):
        middle = np.bincount(patch, uv[:, axis]) / np.bincount(patch).clip(1)
        uv = uv.copy()
        uv[:, axis] -= np.floor(middle)[patch]
    edge = 1.5 / side
    return (uv.clip(edge, 1 - edge) * side + (left, top)) / sheet


def taken(faces, *of):
    used, corners = np.unique(faces, return_inverse=True)
    return *(what[used] for what in of), corners.reshape(-1, 3)


def wheels(parts, axle):
    """One wheel of each axle, the right one, round its own middle."""
    for part in parts:
        at, normals, uv, faces = part["at"], part["normals"], part["uv"], part["faces"]
        right = at[faces].mean(1)[:, 0] > 0
        at, normals, uv, faces = taken(faces[right], at, normals, uv)
        middle = (at.min(0) + at.max(0)) / 2
        print(f"{axle} wheel: {middle.round(3)} metres, {np.ptp(at, axis=0).round(3)} large")
        at, normals, uv, faces = fewer(at - middle, normals, uv, faces, KEEPS["wheels"])
        yield at, normals, on_sheet(uv, faces, "wheels"), faces


def pieces(at, faces):
    """Which of its loose pieces each triangle belongs to, and the middle and size of each piece."""
    spots, to = np.unique(np.round(at, 4), axis=0, return_inverse=True)
    joined = to.reshape(-1)[faces]
    pairs = np.concatenate([joined[:, [0, 1]], joined[:, [1, 2]]])
    one = connected_components(coo_matrix((np.ones(len(pairs)), pairs.T), (len(spots),) * 2), directed=False)[1][joined[:, 0]]
    _, one = np.unique(one, return_inverse=True)
    low, high = np.full((one.max() + 1, 3), np.inf), np.full((one.max() + 1, 3), -np.inf)
    for corner in range(3):
        np.minimum.at(low, one, at[faces[:, corner]])
        np.maximum.at(high, one, at[faces[:, corner]])
    return one, (low + high) / 2, high - low


def windows(part):
    """Each pane by itself: tail lamps and the glass before the headlamps are among them."""
    one, _, _ = pieces(part["at"], part["faces"])
    for which in range(one.max() + 1):
        yield taken(part["faces"][one == which], part["at"], part["normals"])


def steering(part):
    """Which triangles turn with the steering wheel, and which are the needles: we have our own."""
    one, middle, size = pieces(part["at"], part["faces"])
    wheel = (np.hypot(*(middle - WHEEL)[:, :2].T) < 0.12) & (middle[:, 2] > -0.475)
    near = np.any([np.linalg.norm(middle - dial, axis=1) < 0.035 for dial in DIALS], axis=0)
    needle = near & (size.max(1) < 0.035) & (np.median(size, axis=1) < 0.006)
    # The fuel gauge keeps its own.
    needle &= middle[:, 1] > DIALS[0, 1] - 0.01
    print(f"the steering wheel has {wheel.sum()} pieces; {needle.sum()} needles left out")
    return wheel[one], needle[one]


def opened(at, faces):
    """The dials, so that whoever drives can read them: the chrome round each is a deep funnel that covers
    the numbers, and the hub in its middle covers the needle. Both, and the glass, become flatter, the
    chrome narrower and the hub smaller. And all of it grows, faces and all."""
    one, middle, size = pieces(at, faces)
    at = at.copy()
    back = np.array([0, np.sin(TILT), np.cos(TILT)])
    for dial in DIALS:
        close = np.hypot(*(middle - dial)[:, :2].T) < 0.012
        for which in np.flatnonzero(close & (size[:, 0] > 0.03) & (size[:, 0] < 0.11)):
            corners = np.unique(faces[one == which])
            out = at[corners] - dial
            high = out @ back
            flat = out - high[:, None] * back
            far = np.linalg.norm(flat, axis=1)
            new = far
            if size[which, 0] > 0.09:
                new = np.interp(far, [0.028, 0.0505], [0.0395, 0.0505], left=0.0395)
            elif size[which, 0] < 0.045:
                new = far * 0.5
            # A face lies flat already.
            at[corners] = dial + flat * (LARGER * new / far.clip(1e-6))[:, None] + (FORWARD + high * np.where(high > 0.001, 0.42, 1.0))[:, None] * back
    return at


def faces_of(part):
    """The faces of the dials, each whole and on its larger picture."""
    on = part["uv"][part["faces"]]
    middle = part["at"][part["faces"]].mean(1)
    for (box, (left, top, side)), dial in zip(FACES.items(), DIALS):
        low, high = np.array(box[:2]), np.array(box[2:])
        which = ((on > low) & (on < high)).all((1, 2)) & (np.linalg.norm(middle - dial, axis=1) < 0.05 * LARGER + FORWARD)
        at, normals, uv, faces = taken(part["faces"][which], part["at"], part["normals"], part["uv"])
        print(f"a dial's face has {which.sum()} triangles")
        yield which, (at, normals, faces, WHITE, None, ((uv - low) / (high - low) * side + (left, top)) / SHEET)


def within(at, faces, clear, apart=0.03, eye=EYE):
    """Which triangles the driver can see: everything round them, from where the head may move to."""
    spots, whose = points(at, faces[~clear], 0.008)
    hit = np.zeros((~clear).sum(), bool)
    for dx, dy, dz in np.array(np.meshgrid([-0.06, 0.06], [-0.04, 0.06], [-0.12, 0.0, 0.08])).reshape(3, -1).T:
        way = spots - eye - (dx, dy, dz)
        far = np.linalg.norm(way, axis=1)
        turn, high = np.arctan2(way[:, 0], way[:, 2]), np.arcsin((way[:, 1] / far).clip(-1, 1))
        spot = ((high + 2) / apart).astype(int) * 300 + ((turn + 4) / apart).astype(int)
        nearest = np.full(300 * 300, np.inf)
        np.minimum.at(nearest, spot, far)
        hit[whose[far < nearest[spot] * 1.03 + 0.012]] = True
    every = np.zeros(len(faces), bool)
    every[~clear] = hit
    return every


def dashboard(part):
    """What's right before whoever drives. It's of thin plates and slats, which tear when there are fewer triangles."""
    middle = part["at"][part["faces"]].mean(1)
    return (kind(part) == "interior") & (middle[:, 2] > -1.0) & (middle[:, 2] < -0.36) & (middle[:, 1] > 0.5)


def bonnet(part):
    """The bonnet is a loose piece of the body: its triangles."""
    one, middle, size = pieces(part["at"], part["faces"])
    which = (abs(middle[:, 0]) < 0.02) & (size[:, 0] > 1.2) & (size[:, 1] < 0.25) & (size[:, 2] > 0.9) & (middle[:, 2] < -1)
    return which[one]


def opening(parts):
    """Says of each part to what it belongs that opens, and makes the bonnet a part of its own."""
    for part in parts:
        side = {"door_l": PANELS[0], "door_r": PANELS[1]}.get(part["name"][:6], "")
        lid = bonnet(part) if kind(part) == "body_two" and not side else np.zeros(len(part["faces"]), bool)
        for which, panel in ((~lid, side), (lid, PANELS[2])):
            if which.any():
                at, normals, uv, faces = taken(part["faces"][which], part["at"], part["normals"], part["uv"])
                print(f"{panel or 'body'}: {part['name']}, {len(faces)} triangles")
                yield {**part, "at": at, "normals": normals, "uv": uv, "faces": faces, "panel": panel}


def looked_at(parts):
    """Which triangles one sees with all shut, and which only when something is open. A panel keeps all
    of its own: open, one sees it from behind."""
    first = np.cumsum([0] + [len(p["at"]) for p in parts])
    each = lambda what: np.concatenate([np.full(len(p["faces"]), what(p)) for p in parts])
    at, faces = np.concatenate([p["at"] for p in parts]), np.concatenate([p["faces"] + f for p, f in zip(parts, first)])
    glass, panel = each(lambda p: kind(p) == "glass"), each(lambda p: bool(p["panel"]))
    return at, faces, glass, panel


def tub(at):
    """How much light gets there, 0 to 1. Deep in the pickup's bed it's little, and the picture doesn't say so."""
    inside = (abs(at[:, 0]) < 0.62) & (at[:, 2] > 0.42) & (at[:, 2] < 1.86)
    return np.where(inside, 1 - 0.62 * ((0.70 - at[:, 1]) / 0.28).clip(0, 1), 1.0)


def upright(of):
    """The steering wheel leans towards whoever drives: this is how it would be if it didn't."""
    return np.column_stack([of[:, 0], of[:, 1] * np.cos(LEAN) - of[:, 2] * np.sin(LEAN), of[:, 1] * np.sin(LEAN) + of[:, 2] * np.cos(LEAN)])


def convert(model):
    parts = model.parts
    axles = {end: np.concatenate([p["at"] for p in parts if f"{end}_w" in p["path"].rsplit("/", 1)[1]]) for end in ("front", "back")}
    front, back = (axles[end][:, 0].min() / 2 + axles[end][:, 0].max() / 2 for end in ("front", "back"))
    scale = WHEELBASE / (front - back)
    for part in parts:
        part["at"] = turned(part["at"] - [(front + back) / 2, 0, 0]) * scale
        part["normals"] = turned(part["normals"])
        part["name"] = part["path"].rsplit("/", 1)[1]
    still = list(opening([p for p in parts if kind(p) != "wheels"]))
    at, faces, glass, panel = looked_at(still)
    for part in still:
        if kind(part) in ("interior", "glass"):
            part["at"] = opened(part["at"], part["faces"])
    hit = seen(at, faces, glass)
    print(f"{hit.sum()} triangles seen from outside")
    hit |= within(at, faces, glass) | np.concatenate([dashboard(p) for p in still]) | panel
    behind = ~hit
    behind[~panel] &= seen(at, faces[~panel], glass[~panel])
    print(f"{len(hit)} triangles without the wheels, {hit.sum()} of them seen")
    meshes = {name: [] for name in ("paint", "chrome", "matte", "glass", "lens", "bulbs", "amber", "tyre", "rim", "rear tyre", "steering", *OPENS, *BAYS)}
    ends = np.cumsum([len(p["faces"]) for p in still])[:-1]
    for part, which, later in zip(still, np.split(hit, ends), np.split(behind, ends)):
        of = f"{part['panel']} " if part["panel"] else ""
        if later.any() and kind(part) != "glass":
            at, normals, uv, faces = taken(part["faces"][later], part["at"], part["normals"], part["uv"])
            at, normals, uv, faces = fewer(at, normals, uv, faces, KEEPS[kind(part)] * 0.6)
            meshes["bay matte"].append((at, normals, faces, WHITE, None, on_sheet(uv, faces, kind(part))))
        if kind(part) == "glass":
            for at, normals, faces in windows(part):
                size, middle = np.ptp(at, axis=0), (at.min(0) + at.max(0)) / 2
                print(f"  pane at {middle.round(2)}, {size.round(2)} large, {len(faces)} triangles")
                name = "glass" if abs(middle[2]) < 1.5 else "bulbs" if middle[2] > 0 else "lens"
                look = pane(at) if name == "glass" else WHITE
                meshes[of + name].append((at, normals, faces, look, None, np.zeros((len(at), 2))))
        elif which.any():
            if kind(part) == "interior" and "body" in part["name"]:
                wheel, needle = steering(part)
                at, normals, uv, faces = taken(part["faces"][wheel], part["at"] - WHEEL, part["normals"], part["uv"])
                at, normals, uv, faces = fewer(at, normals, uv, faces, 0.6)
                meshes["steering"].append((upright(at), upright(normals), faces, WHITE, None, on_sheet(uv, faces, "interior")))
                which = which & ~wheel & ~needle
                for face, piece in faces_of(part):
                    meshes["matte"].append(piece)
                    which = which & ~face
            name = "paint" if "body" in kind(part) else "matte"
            front = which & dashboard(part)
            for some, keep in ((which & ~front, KEEPS[kind(part)]), (front, 1)):
                if some.any():
                    at, normals, uv, faces = taken(part["faces"][some], part["at"], part["normals"], part["uv"])
                    at, normals, uv, faces = fewer(at, normals, uv, faces, keep) if keep < 1 else (at, normals, uv, faces)
                    meshes[of + name].append((at, normals, faces, WHITE, tub(at) if name == "paint" else None, on_sheet(uv, faces, kind(part))))
    for end, name in (("front", "tyre"), ("back", "rear tyre")):
        for at, normals, uv, faces in wheels([p for p in parts if f"{end}_w" in p["name"]], end):
            meshes[name].append((at, normals, faces, WHITE, None, uv))
    return meshes


if __name__ == "__main__":
    car = Model(sys.argv[1])
    sheets(car, sys.argv[2])
    meshes = convert(car)
    write(meshes, f"{sys.argv[2]}.bin")
    # Where each corner is on the sheet, for all meshes, after everything else.
    with open(f"{sys.argv[2]}.bin", "ab") as file:
        for pieces in meshes.values():
            file.writelines(np.round(piece[5].clip(0, 1) * 65535).astype("<u2").tobytes() for piece in pieces)
