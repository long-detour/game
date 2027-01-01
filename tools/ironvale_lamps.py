"""What the Ironvale gets from us: a bright point in each headlamp, and letters on its number plate.
Used by ironvale.py; the car looks along -Z."""
import numpy as np

# Strokes from point to point, in a box 0.55 wide and 1 high. A third number rounds that corner.
LETTERS = {
    "D": [[(0, 0), (0, 1), (0.55, 1, 0.26), (0.55, 0, 0.26), (0, 0)]],
    "E": [[(0.52, 1), (0, 1), (0, 0), (0.52, 0)], [(0, 0.52), (0.43, 0.52)]],
    "T": [[(-0.02, 1), (0.57, 1)], [(0.275, 1), (0.275, 0)]],
    "O": [[(0.275, 1), (0.55, 1, 0.26), (0.55, 0, 0.26), (0, 0, 0.26), (0, 1, 0.26), (0.275, 1)]],
    "U": [[(0, 1), (0, 0, 0.26), (0.55, 0, 0.26), (0.55, 1)]],
    "R": [[(0, 0), (0, 1), (0.55, 1, 0.24), (0.55, 0.46, 0.24), (0, 0.46)], [(0.28, 0.46), (0.56, 0)]],
}


def ball(middle, radius, sides=10):
    """The front half of one, which faces -Z."""
    up = np.linspace(0, np.pi / 2, 5)
    turn = np.linspace(0, 2 * np.pi, sides + 1)
    flat, deep = np.sin(up)[:, None], np.cos(up)[:, None]
    normals = np.stack([flat * np.cos(turn), flat * np.sin(turn), -deep * np.ones_like(turn)], 2)
    i = np.arange(normals[:, :, 0].size).reshape(len(up), -1)
    a, b, c, d = (q.reshape(-1) for q in (i[:-1, :-1], i[:-1, 1:], i[1:, :-1], i[1:, 1:]))
    normals = normals.reshape(-1, 3)
    faces = np.concatenate([np.column_stack([a, c, b]), np.column_stack([b, c, d])])
    at = np.asarray(middle) + normals * radius
    return at, normals, outwards(at, normals, faces)


def outwards(at, normals, faces):
    """Turns every triangle so that its front is where its normals point."""
    a, b, c = (at[faces[:, i]] for i in range(3))
    wrong = (np.cross(b - a, c - a) * normals[faces[:, 0]]).sum(1) < 0
    faces[wrong] = faces[wrong][:, ::-1]
    return faces


def rounded(stroke, steps=5):
    """Its points, with an arc in place of each rounded corner."""
    points = np.array([p[:2] for p in stroke], float)
    path = []
    for i, p in enumerate(stroke):
        if len(p) < 3:
            path.append(points[i])
            continue
        to = [(points[j] - points[i]) / np.linalg.norm(points[j] - points[i]) * p[2] for j in (i - 1, i + 1)]
        for turn in np.linspace(0, np.pi / 2, steps + 1):
            path.append(points[i] + to[0] * (1 - np.sin(turn)) + to[1] * (1 - np.cos(turn)))
    return np.array(path)


def pressed(path, wide, deep):
    """A stroke pressed out of the metal: flat on top, sloping at its sides. It faces +Z."""
    along = np.diff(path, axis=0)
    along /= np.linalg.norm(along, axis=1)[:, None]
    shut = np.allclose(path[0], path[-1])
    before = np.vstack([along[-1:] if shut else along[:1], along])
    after = np.vstack([along, along[:1] if shut else along[-1:]])
    left = lambda of: np.column_stack([-of[:, 1], of[:, 0]])
    middle = left(before) + left(after)
    # Further out where it bends, so that it stays as wide.
    out = middle / (middle * left(after)).sum(1)[:, None]
    at, normals = [], []
    for side, top, lean in ((-1, 0, -1), (-0.6, 1, -1), (-0.6, 1, 0), (0.6, 1, 0), (0.6, 1, 1), (1, 0, 1)):
        at.append(np.column_stack([path + out * side * wide / 2, np.full(len(path), top * deep)]))
        normals.append(np.column_stack([out * lean * 0.8, np.ones(len(path))]))
    normals = np.concatenate(normals)
    i, n = np.arange(len(path) - 1), len(path)
    faces = [[i + s * n, i + s * n + 1, i + s * n + n, i + s * n + 1, i + s * n + n + 1, i + s * n + n] for s in (0, 2, 4)]
    faces = np.concatenate([np.column_stack(f).reshape(-1, 3) for f in faces])
    at = np.concatenate(at)
    return at, normals / np.linalg.norm(normals, axis=1)[:, None], outwards(at, normals, faces)


def word(text, middle, high):
    """Seen from behind the car, along -Z."""
    step, left = 0.80, -(0.80 * (len(text) - 1) + 0.55) / 2
    pieces, first = [], 0
    for i, letter in enumerate(text):
        for stroke in LETTERS[letter]:
            path = (rounded(stroke) + (left + step * i, -0.5)) * high
            at, normals, faces = pressed(path, high * 0.17, 0.0015)
            pieces.append((at + middle, normals, faces + first))
            first += len(at)
    return tuple(np.concatenate(of) for of in zip(*pieces))


def dress(meshes, lamps, plate):
    """`lamps` has the middle of each bowl and `plate` that of the plate."""
    for middle in lamps:
        piece = ball(middle, 0.014)
        meshes["lens"].append((*piece, (1.0, 1.0, 1.0, 1.0), np.ones(len(piece[0]))))
    piece = word("DETOUR", plate + [0.0, 0.0, 0.002], 0.052)
    meshes["matte"].append((*piece, (0.02, 0.035, 0.09, 1.0), np.ones(len(piece[0]))))
