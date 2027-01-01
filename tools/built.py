"""built.py PHOTOS OUT: the surfaces of the race track's stands, pits and fences.

PHOTOS/NAME/ has diff.jpg, nor.jpg and rough.jpg from Poly Haven (1k), and PHOTOS/armco/ the rail of Rowan
Park as ARMCO_diff.png and ARMCO_nor.png. Their colour is taken out, so that
each thing can be painted: mid grey is the paint as it is. The boards and the wire net are drawn here, and
the names on the boards are made up. Each as NAME.webp and NAME_n.webp (normal x and y, roughness)."""
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont

SIZE = 1024
FONTS = '/usr/share/fonts/truetype/liberation/LiberationSans'
SURFACES = (('concrete', 'concrete_wall_008', 1.), ('sheet', 'blue_metal_plate', .8),
            ('ribs', 'box_profile_metal_sheet', 1.), ('shutter', 'painted_metal_shutter', 1.))
# What it says, how, ink, ground.
BOARDS = (('QUILLMARE', '-BoldItalic', '#f2f2f0', '#0c0e12'), ('OTTERBANK TEA', '-Bold', '#f4ead0', '#17402f'),
          ('VOSKERRY OIL', '-BoldItalic', '#14161a', '#d9771c'), ('LONG DETOUR', '-Bold', '#14161c', '#e9e9e6'),
          ('MARROWBY', 'Narrow-BoldItalic', '#c8232a', '#0b0c10'), ('PUDDLE & SONS', '-Bold', '#f0f2f4', '#1d4f8c'),
          ('SLOW LANE CAFE', 'Narrow-Bold', '#1b1b1b', '#e5b91e'), ('THE LONG WAY ROUND', 'Narrow-Bold', '#f0f0ee', '#8a1b20'))

def photo(folder, name, part, mode='RGB'):
    im = Image.open(f'{folder}/{name}/{part}.jpg').convert(mode).resize((SIZE, SIZE), Image.LANCZOS)
    return np.asarray(im, 'f4') / 255

def save(out, name, colour, normal, rough):
    to = lambda a: Image.fromarray((np.clip(a, 0, 1) * 255 + .5).astype('u1'))
    to(colour).save(f'{out}/{name}.webp', quality=82, method=6)
    n = to(np.dstack([normal[..., :2], rough]))
    n.resize((SIZE // 2,) * 2, Image.LANCZOS).save(f'{out}/{name}_n.webp', quality=86, method=6)

def blurred(a, wide):
    """As one that repeats."""
    far = np.fft.fftfreq(SIZE)
    keep = np.exp(-2 * (np.pi * wide) ** 2 * (far[:, None] ** 2 + far[None] ** 2))
    return np.fft.ifft2(np.fft.fft2(a) * keep).real.astype('f4')

def board(words, face, ink, ground):
    im = Image.new('RGB', (SIZE, SIZE // 4), ground)
    draw = ImageDraw.Draw(im)
    size = 190
    while draw.textlength(words, font := ImageFont.truetype(f'{FONTS}{face}.ttf', size)) > SIZE * .88:
        size -= 2
    draw.text((SIZE / 2, SIZE / 8), words, ink, font, 'mm')
    draw.rectangle((6, 6, SIZE - 7, SIZE // 4 - 7), outline=ink, width=3)
    return np.asarray(im, 'f4') / 255

def net():
    """A square metre of wire, woven in diamonds of five centimetres."""
    big = SIZE * 2
    im = Image.new('L', (big, big))
    draw, step = ImageDraw.Draw(im), big // 20
    for i in range(-20, 41):
        for way in (1, -1):
            x = i * step
            draw.line((x, 0, x + way * big, big), fill=255, width=13)
    a = np.asarray(im.resize((SIZE, SIZE), Image.LANCZOS), 'f4') / 255
    return np.dstack([np.full((SIZE, SIZE, 3), .5, 'f4'), a])

def rail(folder):
    """Three waves of a guard rail, the lower half of its picture: it's the more worn one."""
    def part(name):
        im = Image.open(f'{folder}/armco/ARMCO_{name}.png').convert('RGB')
        w, h = im.size
        return np.asarray(im.crop((0, h // 2, int(w * .803), h)).resize((SIZE, SIZE), Image.LANCZOS), 'f4') / 255
    light = part('diff') ** 2.2
    light *= .2159 / light.mean()
    return light ** (1 / 2.2), part('nor'), .42 + .4 * np.clip(.25 - light.mean(2), 0, .25) / .25

def main(folder, out):
    flat = np.full((SIZE, SIZE, 3), .5, 'f4')
    worn = photo(folder, 'blue_metal_plate', 'diff').mean(2)
    worn /= worn.mean()
    for name, source, strong in SURFACES:
        light = photo(folder, source, 'diff') ** 2.2
        grey = light.mean(2, keepdims=True)
        even = blurred(grey[..., 0], 90)[..., None]
        # Large blotches would show how often the picture repeats.
        grey = (grey / (even * .6 + grey.mean() * .4)) ** strong
        rough = photo(folder, source, 'rough', 'L')
        save(out, name, (.2159 * np.repeat(grey, 3, 2)) ** (1 / 2.2), photo(folder, source, 'nor'), rough)
    for i in range(2):
        rows = np.vstack([board(*b) for b in BOARDS[i * 4:i * 4 + 4]])
        save(out, f'boards{i}', rows * np.clip(worn, .75, 1.1)[..., None] ** .5, flat, flat[..., 0] * .8)
    save(out, 'net', net(), flat, flat[..., 0])
    save(out, 'rail', *rail(folder))

main(*sys.argv[1:3])
