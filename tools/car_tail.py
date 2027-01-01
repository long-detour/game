"""What CarConcept's bare tail gets from us: a strip of light, a panel with slats and a plate, exhausts
and a diffuser. All of it lies on the artist's own surface. Used by car.py; the car looks along -Z."""
import numpy as np


class Tail:
    """Where the paint is, seen from behind."""

    def __init__(self, paint):
        corners = np.concatenate([at[faces] for at, _, faces, *_ in paint])
        self.corners = corners[corners[:, :, 2].max(1) > 1.2]

    def z(self, x, y):
        a, b, c = (self.corners[:, i] for i in range(3))
        u, v, p = b - a, c - a, np.array([x, y]) - a[:, :2]
        area = u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]
        area = np.where(np.abs(area) < 1e-9, 1e-9, area)
        s = (p[:, 0] * v[:, 1] - p[:, 1] * v[:, 0]) / area
        t = (u[:, 0] * p[:, 1] - u[:, 1] * p[:, 0]) / area
        on = (s >= -1e-4) & (t >= -1e-4) & (s + t <= 1.0001)
        z = a[:, 2] + s * u[:, 2] + t * v[:, 2]
        return z[on].max() if on.any() else None

    def sheet(self, x, y, out, lean=0.0, steps=(40, 4)):
        """A sheet `out` metres behind the paint. Its sides lean in by `lean` at the lower end."""
        rows = []
        for j in range(steps[1] + 1):
            k = j / steps[1]
            high = y[0] + (y[1] - y[0]) * k
            wide = 1 - lean * (1 - k)
            row = [(x[0] + (x[1] - x[0]) * i / steps[0]) * wide for i in range(steps[0] + 1)]
            found = [self.z(a, high) for a in row]
            known = [i for i, z in enumerate(found) if z is not None]
            rows.append([(a, high, np.interp(i, known, [found[j] for j in known]) + out) for i, a in enumerate(row)])
        return grid(np.array(rows))


def grid(points):
    """Corners, normals and faces of a sheet that looks backwards, +Z."""
    high, wide = points.shape[:2]
    normals = np.cross(np.gradient(points, axis=1), np.gradient(points, axis=0)).reshape(-1, 3)
    normals /= np.linalg.norm(normals, axis=1, keepdims=True).clip(1e-9)
    i = np.arange(high * wide).reshape(high, wide)
    a, b, c, d = (q.reshape(-1) for q in (i[:-1, :-1], i[:-1, 1:], i[1:, :-1], i[1:, 1:]))
    return points.reshape(-1, 3), normals, np.concatenate([np.column_stack([a, b, c]), np.column_stack([b, d, c])])


def box(low, high):
    low, high = np.array(low, float), np.array(high, float)
    at, normals, faces = [], [], []
    for axis in range(3):
        for side in (0, 1):
            first = len(at) * 4
            p, q = (axis + 1) % 3, (axis + 2) % 3
            face = np.tile(low, (4, 1))
            face[:, axis] = (low, high)[side][axis]
            face[[1, 3], p], face[[2, 3], q] = high[p], high[q]
            normal = np.zeros(3)
            normal[axis] = 2 * side - 1
            at.append(face)
            normals.append(np.tile(normal, (4, 1)))
            faces += [[first, first + 1, first + 3], [first, first + 3, first + 2]] if side else \
                     [[first, first + 3, first + 1], [first, first + 2, first + 3]]
    return np.concatenate(at), np.concatenate(normals), np.array(faces)


def pipe(x, y, z, radius, sides=24):
    """An exhaust: its outside, its lip and the way in."""
    outline = [(radius, z[0], (1, 0)), (radius, z[1], (1, 0)), (radius, z[1], (0, 1)), (radius * 0.86, z[1], (0, 1)),
               (radius * 0.86, z[1], (-1, 0)), (radius * 0.86, z[1] - 0.12, (-1, 0))]
    turn = np.linspace(0, 2 * np.pi, sides + 1)
    at, normals, faces = [], [], []
    for r, along, (out, back) in outline:
        at.append(np.column_stack([x + r * np.cos(turn), y + r * np.sin(turn), np.full(sides + 1, along)]))
        normals.append(np.column_stack([out * np.cos(turn), out * np.sin(turn), np.full(sides + 1, back)]))
    for ring in (0, 2, 4):
        for i in range(sides):
            a, b = ring * (sides + 1) + i, (ring + 1) * (sides + 1) + i
            faces += [[a, a + 1, b], [a + 1, b + 1, b]]
    return np.concatenate(at), np.concatenate(normals), np.array(faces)


def dress(meshes):
    tail = Tail(meshes["paint"])
    def add(mesh, piece, colour, stuff=0, open_=1.0):
        at, normals, faces = piece
        meshes[mesh].append((at, normals, faces, (*colour, 1.0 + 2.0 * stuff), np.full(len(at), open_)))
    black, dark = (0.006, 0.006, 0.007), (0.02, 0.02, 0.022)
    # A strip of light from lamp to lamp, in a black band.
    add("matte", tail.sheet((-0.80, 0.80), (0.735, 0.785), 0.003, steps=(60, 3)), black)
    add("bulbs", tail.sheet((-0.77, 0.77), (0.754, 0.766), 0.007, steps=(60, 1)), (1.0, 1.0, 1.0))
    # Where the heat of the engine comes out.
    add("matte", tail.sheet((-0.66, 0.66), (0.44, 0.64), 0.003, lean=0.14, steps=(50, 6)), black, open_=0.5)
    for i in range(6):
        y = 0.458 + 0.032 * i
        wide = 0.645 * (1 - 0.14 * (1 - (y - 0.44) / 0.2))
        add("matte", tail.sheet((-wide, wide), (y, y + 0.011), 0.014, steps=(50, 1)), dark, 3)
    add("matte", tail.sheet((-0.20, 0.20), (0.478, 0.594), 0.017, steps=(8, 2)), black)
    add("matte", tail.sheet((-0.185, 0.185), (0.490, 0.582), 0.020, steps=(8, 2)), (0.42, 0.40, 0.34))
    for i in range(7):
        if i != 3:
            x = -0.155 + 0.046 * i
            add("matte", tail.sheet((x, x + 0.028), (0.508, 0.564), 0.022, steps=(2, 1)), black)
    end = tail.z(0.0, 0.42) or 1.8
    for x in (-0.36, 0.36):
        add("chrome", pipe(x, 0.275, (end - 0.35, end + 0.01), 0.048), (1.0, 1.0, 1.0))
        add("matte", pipe(x, 0.275, (end - 0.34, end - 0.10), 0.040), black)
    for x in (-0.62, -0.20, 0.0, 0.20, 0.62):
        add("matte", box((x - 0.006, 0.10, end - 0.42), (x + 0.006, 0.245, end - 0.01)), dark, 3)
    return meshes
