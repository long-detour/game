"""Paints the race car by where a spot is on the car, and not on its picture, so that one line runs over
all its pieces. For tools/racer.py."""
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import distance_transform_edt

# How high the blue reaches, metres, from the nose to the tail: it begins as a lip and rises to the haunches. What's
# flat on top stays pale, as that's where one sees the clouds from behind.
ALONG = [-2.3, -1.9, -1.3, -0.6, 0.1, 0.7, 1.15, 1.5, 1.8, 2.5]
HIGH = [0.27, 0.31, 0.36, 0.40, 0.47, 0.57, 0.64, 0.68, 0.70, 0.70]
# Up to where it's black: the sills, and at the tail the whole foot, which makes it lighter to look at.
FOOT = [0.20, 0.22, 0.24, 0.27, 0.27, 0.27, 0.27, 0.28, 0.34, 0.50]
BLACK = np.array([17, 18, 21])
# The edge between them, and how wide the change from one colour to the next is.
EDGE, SOFT = 0.022, 0.003
SPOTS = 1024


def spots(parts, side=SPOTS, apart=0.002):
    """Where on the car each spot of their picture is, metres."""
    sums, many = np.zeros((side * side, 3)), np.zeros(side * side)
    random = np.random.default_rng(1)
    for part in parts:
        at, uv = part["at"][part["faces"]], part["uv"][part["faces"]]
        area = np.linalg.norm(np.cross(at[:, 1] - at[:, 0], at[:, 2] - at[:, 0]), axis=1) / 2
        which = np.repeat(np.arange(len(at)), np.ceil(area / apart**2).astype(int).clip(3))
        share = random.dirichlet([1, 1, 1], len(which))[:, :, None]
        to = ((uv[which] * share).sum(1) % 1 * side).astype(int).clip(0, side - 1)
        to = to[:, 1] * side + to[:, 0]
        where = (at[which] * share).sum(1)
        many += np.bincount(to, minlength=side * side)
        for axis in range(3):
            sums[:, axis] += np.bincount(to, where[:, axis], side * side)
    there = (many > 0).reshape(side, side)
    at = (sums / many.clip(1)[:, None]).reshape(side, side, 3)
    near = distance_transform_edt(~there, return_distances=False, return_indices=True)
    return at[tuple(near)]


def larger(at, side):
    each = [Image.fromarray(at[..., axis].astype(np.float32)).resize((side, side), Image.BILINEAR) for axis in range(3)]
    return np.stack([np.asarray(one) for one in each], 2)


def painted(of, paint, light, at, colours):
    """The picture, with our colours where it has paint: below the line, above it, and the edge between."""
    low, high, edge = colours
    at = larger(at, of.shape[1])
    over = at[..., 1] - PchipInterpolator(ALONG, HIGH)(at[..., 2].clip(ALONG[0], ALONG[-1]))
    step = lambda by: ((over - by) / SOFT + 0.5).clip(0, 1)[..., None]
    to = low + (edge - low) * step(0)
    to = to + (high - to) * step(EDGE)
    over = at[..., 1] - PchipInterpolator(ALONG, FOOT)(at[..., 2].clip(ALONG[0], ALONG[-1]))
    to = BLACK + (to - BLACK) * step(0)
    return np.where(paint[..., None], to * light[..., None], of)


def grown(which, by):
    return np.asarray(Image.fromarray(which.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(by))) > 0


def closed(which, by=7):
    """Without the thin lines in it, where one colour met the other."""
    return ~grown(~grown(which, by), by)


def lettered(of, paint, at, font, sides, behind):
    """Words on it, upright wherever its picture turns them: each has a middle, a height in metres and a colour.
    On the sides the middle is how far along and how high, and behind it's how far right and how high."""
    at = larger(at, of.shape[1])
    across, up, along = at[..., 0], at[..., 1], at[..., 2]
    places = [(word, -right * along, -right * middle[0], (right * across > 0.7) & (along < 2.06), middle[1], high, colour)
              for word, middle, high, colour in sides for right in (-1, 1)]
    places += [(word, across, middle[0], along > 2.06, middle[1], high, colour) for word, middle, high, colour in behind]
    for word, reads, middle, there, height, high, colour in places:
        left, top, right, bottom = ImageFont.truetype(font, 200).getbbox(word)
        page = Image.new("L", (right - left + 8, bottom - top + 8))
        ImageDraw.Draw(page).text((4 - left, 4 - top), word, 255, ImageFont.truetype(font, 200))
        fine = (bottom - top) / high
        x, y = (reads - middle) * fine + page.width / 2, (height - up) * fine + page.height / 2
        within = there & paint & (x >= 0) & (x < page.width) & (y >= 0) & (y < page.height)
        ink = np.asarray(page.filter(ImageFilter.BoxBlur(3)))[y[within].astype(int), x[within].astype(int)] / 255
        of[within] += (np.array(colour) - of[within]) * ink[:, None]
    return of
