"""What the Ironvale gets from us: a bright point in each headlamp, and letters on its number plate.
Used by ironvale.py; the car looks along -Z."""
import numpy as np

LETTERS = {
    "D": "11110 10001 10001 10001 10001 10001 11110", "E": "11111 10000 10000 11110 10000 10000 11111",
    "T": "11111 00100 00100 00100 00100 00100 00100", "O": "01110 10001 10001 10001 10001 10001 01110",
    "U": "10001 10001 10001 10001 10001 10001 01110", "R": "11110 10001 10001 11110 10100 10010 10001",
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


def word(text, middle, high):
    """Seen from behind the car, along -Z: a small sheet for each run of dots in a row."""
    dot = high / 7
    left = middle[0] - dot * (len(text) * 6 - 1) / 2
    at, faces = [], []
    for i, letter in enumerate(text):
        for j, row in enumerate(LETTERS[letter].split()):
            runs = np.flatnonzero(np.diff(np.array([0, *map(int, row), 0]))).reshape(-1, 2)
            for start, end in runs:
                x = left + dot * (i * 6 + np.array([start, end]))
                y = middle[1] + high / 2 - dot * np.array([j + 1, j])
                first = len(at)
                at += [(x[0], y[0], middle[2]), (x[1], y[0], middle[2]), (x[1], y[1], middle[2]), (x[0], y[1], middle[2])]
                faces += [[first, first + 1, first + 2], [first, first + 2, first + 3]]
    return np.array(at), np.tile([0.0, 0.0, 1.0], (len(at), 1)), np.array(faces)


def dress(meshes, lamps, plate):
    """`lamps` has the middle of each bowl and `plate` that of the plate."""
    for middle in lamps:
        piece = ball(middle, 0.014)
        meshes["lens"].append((*piece, (1.0, 1.0, 1.0, 1.0), np.ones(len(piece[0]))))
    piece = word("DETOUR", plate + [0.0, 0.0, 0.004], 0.050)
    meshes["matte"].append((*piece, (0.02, 0.035, 0.09, 1.0), np.ones(len(piece[0]))))
