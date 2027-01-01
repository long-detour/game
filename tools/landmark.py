"""landmark.py MODELS OUT: packs the larger models of other artists (a barn, a boat) as scan.py packs the
scans. MODELS/NAME/NAME.glb is as Sketchfab gives it out; who made each is in docs/sources.md."""
import io
import json
import struct
import sys

import numpy as np
from PIL import Image

from scan import fewer, pack

# Name: (the meshes taken, how many triangles are left at best, the size of its picture, metres in one of its
# own units).
LANDMARKS = {
    'red-barn': (['Barn_Barn_0'], 16000, 1024, 1.0),
    'old-boat': (['Boat_Main_0', 'Oar1_Main_0', 'Oar2_Main_0'], 3600, 1024, 0.01),
}

def world(nodes, parents, i):
    m = np.eye(4)
    while i is not None:
        m = np.array(nodes[i].get('matrix', np.eye(4).ravel()), 'f8').reshape(4, 4).T @ m
        i = parents.get(i)
    return m

def read(path):
    data = open(path, 'rb').read()
    size = struct.unpack_from('<I', data, 12)[0]
    g = json.loads(data[20:20 + size])
    body = data[28 + size:]
    def view(i):
        v = g['bufferViews'][i]
        return v, body[v.get('byteOffset', 0):v.get('byteOffset', 0) + v['byteLength']]
    def numbers(i):
        a = g['accessors'][i]
        v, raw = view(a['bufferView'])
        kind = {5126: 'f4', 5125: 'u4', 5123: 'u2'}[a['componentType']]
        k = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4}[a['type']]
        step = v.get('byteStride') or k * np.dtype(kind).itemsize
        raw = np.frombuffer(raw, 'u1')[a.get('byteOffset', 0):]
        rows = np.lib.stride_tricks.as_strided(raw, (a['count'], k * np.dtype(kind).itemsize), (step, 1))
        return np.frombuffer(rows.tobytes(), kind).reshape(-1, k)
    picture = lambda t: Image.open(io.BytesIO(view(g['images'][g['textures'][t['index']]['source']]['bufferView'])[1]))
    return g, numbers, picture

def main(models, out):
    for name, (taken, most, size, unit) in LANDMARKS.items():
        g, numbers, picture = read(f'{models}/{name}/{name}.glb')
        parents = {c: i for i, n in enumerate(g['nodes']) for c in n.get('children', [])}
        P, N, T, I, first, look = [], [], [], [], 0, None
        for i, node in enumerate(g['nodes']):
            if node.get('name') not in taken:
                continue
            m = world(g['nodes'], parents, i)
            turn = m[:3, :3] / np.cbrt(abs(np.linalg.det(m[:3, :3])))
            for p in g['meshes'][node['mesh']]['primitives']:
                a = p['attributes']
                x = numbers(a['POSITION'])
                P.append((x @ m[:3, :3].T + m[:3, 3]) * unit)
                N.append(numbers(a['NORMAL']) @ turn.T)
                T.append(numbers(a['TEXCOORD_0']))
                I.append(numbers(p['indices']).ravel().astype('u4') + first)
                first += len(x)
                look = g['materials'][p['material']]
        P, N, T = (np.ascontiguousarray(np.concatenate(x), 'f4') for x in (P, N, T))
        I = np.concatenate(I)
        left = fewer(P, N, T, I, most, False)
        open(f'{out}/{name}.bin', 'wb').write(np.array([1], '<u4').tobytes() + pack(P, N, T, left))
        small = lambda t, s: np.asarray(picture(t).convert('RGB').resize((s, s), Image.LANCZOS), 'f4')
        surface = look['pbrMetallicRoughness']
        # The shade in its corners lies in the colour, as the shader has no place of its own for it.
        shade = small(look['occlusionTexture'], size)[..., :1] / 255
        colour = small(surface['baseColorTexture'], size) * (0.35 + 0.65 * shade)
        Image.fromarray(colour.astype('u1')).save(f'{out}/{name}.webp', quality=78, method=6)
        rough = small(surface['metallicRoughnessTexture'], size // 2)[..., 1:2] if 'metallicRoughnessTexture' in surface else np.full((size // 2, size // 2, 1), 210.0)
        bumps = np.dstack([small(look['normalTexture'], size // 2)[..., :2], rough])
        Image.fromarray(bumps.astype('u1')).save(f'{out}/{name}_n.webp', quality=80, method=6)
        print(name, len(I) // 3, '>', len(left) // 3, 'from', P.min(0).round(2), 'to', P.max(0).round(2), 'uv', T.min(0), T.max(0))

if __name__ == '__main__':
    main(*sys.argv[1:3])
