"""paddock.py GLB OUT: what people brought to the race track, from Rowan Park: lorries, motorhomes, a
tent, a marshal's tower and a light mast, as OUT/paddock.bin and a picture for each kind.

paddock.bin: how many models; for each how many corners and how many indices, its size (its furthest
number, metres), then corners of 16 bytes (place as 3 x i16 of the size, 2 empty bytes, normal as
3 x i8, which picture, place in it as 2 x u16), then the indices as u16."""
import io
import json
import struct
import sys
import numpy as np
from PIL import Image, ImageDraw
Image.MAX_IMAGE_PIXELS = None

SIZE = 1024
INCH = .0254
MODELS = ('TRUCK_A', 'TRUCK_C', 'MOTORHOME_A', 'MOTORHOME_C', 'BUILDING_MECHANIC_TENT', 'MARSHALL_TOWER', 'FLOODLIGHT')
PICTURES = {'TRUCK': 'truck', 'MOTORHOME': 'motorhome', 'TRACK_PROPS': 'props', 'ROWAN_PARK_CLUBHOUSE': 'wood'}
# The maker's sign on the motorhomes' grilles, as shares of the picture: a round place, and how large.
BADGES = ((.932, .770, .0095), (.932, .314, .0095), (.315, .077, .0095))

class Glb:
    def __init__(self, path):
        self.file = open(path, 'rb')
        self.file.read(12)
        long = struct.unpack('<I', self.file.read(8)[:4])[0]
        self.json = json.loads(self.file.read(long))
        self.start = 20 + long + 8

    def view(self, i, skip=0, many=None):
        v = self.json['bufferViews'][i]
        self.file.seek(self.start + v.get('byteOffset', 0) + skip)
        return self.file.read(many or v['byteLength'] - skip)

    def numbers(self, i):
        a = self.json['accessors'][i]
        kind = {5126: 'f4', 5125: 'u4', 5123: 'u2'}[a['componentType']]
        wide = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4}[a['type']] * np.dtype(kind).itemsize
        step = self.json['bufferViews'][a['bufferView']].get('byteStride', wide)
        raw = self.view(a['bufferView'], a.get('byteOffset', 0), step * (a['count'] - 1) + wide)
        rows = [raw[k * step:k * step + wide] for k in range(a['count'])] if step != wide else [raw]
        return np.frombuffer(b''.join(rows), kind).reshape(a['count'], -1)

def pack(glb, name):
    node = next(n for n in glb.json['nodes'] if 'mesh' in n and n.get('name', '').startswith(name))
    places, normals, uvs, kinds, indices, first = [], [], [], [], [], 0
    for p in glb.json['meshes'][node['mesh']]['primitives']:
        at = p['attributes']
        # Theirs has z up.
        turned = lambda a: np.stack([a[:, 0], a[:, 2], -a[:, 1]], 1)
        places.append(turned(glb.numbers(at['POSITION'])) * INCH)
        normals.append(turned(glb.numbers(at['NORMAL'])))
        uvs.append(glb.numbers(at['TEXCOORD_0']))
        picture = list(PICTURES).index(glb.json['materials'][p['material']]['name'])
        kinds.append(np.full(len(places[-1]), picture))
        indices.append(glb.numbers(p['indices']).ravel().astype(int) + first)
        first += len(places[-1])
    P, N, T, K, I = map(np.concatenate, (places, normals, uvs, kinds, indices))
    middle = (P.max(0) + P.min(0)) / 2
    P = P - [middle[0], P[:, 1].min(), middle[2]]
    T = T - np.floor(T.min(0))
    assert T.max() < 8, (name, T.max())
    size = np.abs(P).max()
    v = np.zeros(len(P), [('p', '<i2', 3), ('no', 'u1', 2), ('n', 'i1', 3), ('k', 'u1'), ('t', '<u2', 2)])
    v['p'] = np.round(P / size * 32767)
    v['n'] = np.round(N * 127)
    v['k'] = K
    v['t'] = np.round(T / 8 * 65535)
    print(name, len(I) // 3, 'triangles', np.ptp(P, 0).round(1), 'turns', T.max().round(2))
    body = np.array([len(v), len(I)], '<u4').tobytes() + np.array([size], '<f4').tobytes()
    assert v.dtype.itemsize == 16
    return body + v.tobytes() + I.astype('<u2').tobytes() + b'\0' * (len(I) % 2 * 2)

def picture(glb, source, name, out):
    material = next(m for m in glb.json['materials'] if m.get('name') == source)
    texture = material['pbrMetallicRoughness']['baseColorTexture']['index']
    i = glb.json['images'][glb.json['textures'][texture]['source']]['bufferView']
    im = Image.open(io.BytesIO(glb.view(i))).convert('RGB')
    if name == 'motorhome':
        draw = ImageDraw.Draw(im)
        for x, y, r in BADGES:
            draw.ellipse([(x - r) * im.width, (y - r) * im.height, (x + r) * im.width, (y + r) * im.height], '#1c1e20')
    im.resize((SIZE, SIZE), Image.LANCZOS).save(f'{out}/{name}.webp', quality=82, method=6)

def main(path, out):
    glb = Glb(path)
    with open(f'{out}/paddock.bin', 'wb') as file:
        file.write(np.array([len(MODELS)], '<u4').tobytes() + b''.join(pack(glb, name) for name in MODELS))
    for source, name in PICTURES.items():
        picture(glb, source, name, out)
    flat = Image.new('RGB', (SIZE // 2,) * 2, (128, 128, 110))
    flat.save(f'{out}/smooth_n.webp', quality=80, method=6)

main(*sys.argv[1:3])
