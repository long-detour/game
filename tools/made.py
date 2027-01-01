"""made.py PHOTOS OUT: the surfaces of what people have built, from Poly Haven's photographs (1k): wood and
stone as they are, and zinc with rust on it put together from two. Each as NAME.webp (colour) and
NAME_n.webp (normal x and y, roughness). PHOTOS/NAME/ has diff.jpg, nor.jpg and rough.jpg."""
import sys
import numpy as np
from PIL import Image

def photo(folder, name, part, size):
    im = Image.open(f'{folder}/{name}/{part}.jpg').convert('RGB').resize((size, size), Image.LANCZOS)
    return np.asarray(im, 'f4') / 255

def save(out, name, colour, normal, rough):
    to = lambda a: Image.fromarray((np.clip(a, 0, 1) * 255 + .5).astype('u1'))
    to(colour).save(f'{out}/{name}.webp', quality=76, method=6)
    n = to(np.dstack([normal[..., :2], rough]))
    n.resize((n.width // 2,) * 2, Image.LANCZOS).save(f'{out}/{name}_n.webp', quality=80, method=6)

def main(folder, out):
    for name, source, size, grey in (('wood', 'rough_wood', 1024, 0.), ('stone', 'rock_wall_10', 1024, .62)):
        c = photo(folder, source, 'diff', size)
        mean = c.mean(2, keepdims=True)
        # The dry stone is orange in the photograph; here it's the grey of the rocks on the hill.
        c = (c * (1 - grey) + mean * np.array([1.04, 1., .93]) * grey) * (1 + .7 * grey)
        save(out, name, c, photo(folder, source, 'nor', size), photo(folder, source, 'rough', size)[..., 0])
    size = 512
    spots = photo(folder, 'rusty_metal_02', 'diff', size)
    old = photo(folder, 'rusty_metal_sheet', 'diff', size)
    # Where it's orange there's rust.
    rust = np.clip((spots[..., 0] - spots[..., 2] - .30) / .35, 0, 1)[..., None] * .8
    zinc = old.mean(2, keepdims=True) * np.array([.98, 1., 1.02]) * .95
    brown = spots * np.array([.50, .42, .55])
    rough = .48 + .12 * (old.mean(2) - .5) + .35 * rust[..., 0]
    save(out, 'steel', zinc * (1 - rust) + brown * rust, photo(folder, 'rusty_metal_02', 'nor', size), rough)

main(*sys.argv[1:3])
