"""Draws the sample scene a second time and compares it with the program's.

    cargo run --release -- picture.png 500
    cargo run --release -- picture.ppm 500
    python3 tools/compare/picture.py picture.png picture.ppm [rays] [processes]

Needs Python 3 with NumPy and Pillow, and takes about a minute. Nothing here
comes from the Rust code: the scene is written out again from its description
and the physics is worked out in other ways where there are any (see the
comments). This picture is small, one pixel for a square of the program's
pixels. Both are partly chance, so the question is whether they differ by
more than chance allows. Pillow reads both files, so this also checks that
they are proper files.
"""

import math
import sys
from multiprocessing import Pool

import numpy as np
from PIL import Image

WIDTH, HEIGHT = 96, 54
RAYS = int(sys.argv[3]) if len(sys.argv) > 3 else 2000
PROCESSES = int(sys.argv[4]) if len(sys.argv) > 4 else 4

MATT, METAL, GLASS = 0, 1, 2


def unit(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True)


def dot(a, b):
    return np.einsum("ij,ij->i", a, b)


# Each shape gives a function from rays to the distance of the first hit
# (infinite if there is none) and the direction out, whatever its length.
# Directions of rays have length 1.
NEAR = 1e-5


def floor():
    def hit(o, d):
        with np.errstate(all="ignore"):
            t = -o[:, 1] / d[:, 1]
        return np.where(t > NEAR, t, np.inf), np.broadcast_to([0.0, 1, 0], d.shape)
    return hit


def ball(center, radius):
    """The textbook formula."""
    def hit(o, d):
        to = np.array(center) - o
        half = dot(to, d)
        root = half**2 - dot(to, to) + radius**2
        chord = np.sqrt(np.maximum(root, 0))
        t = np.where(half - chord > NEAR, half - chord, half + chord)
        t = np.where((root > 0) & (t > NEAR), t, np.inf)
        return t, o + d * np.where(np.isfinite(t), t, 0)[:, None] - center
    return hit


def flat(corner, u, v, inside):
    """Solves o + t d = corner + a u + b v by Cramer's rule; a and b say
    whether the point is part of the shape."""
    corner, u, v = (np.array(x, float) for x in (corner, u, v))
    n = np.cross(u, v)

    def hit(o, d):
        w = o - corner
        with np.errstate(all="ignore"):
            scale = -1 / (d @ n)
            t = (w @ n) * scale
            a = dot(np.cross(d, w), np.broadcast_to(v, d.shape)) * -scale
            b = dot(np.cross(d, w), np.broadcast_to(u, d.shape)) * scale
            return np.where((t > NEAR) & inside(a, b), t, np.inf), np.broadcast_to(n, d.shape)
    return hit


def quad(corner, u, v):
    return flat(corner, u, v, lambda a, b: (a >= 0) & (a <= 1) & (b >= 0) & (b <= 1))


def triangle(a, b, c):
    return flat(a, np.subtract(b, a), np.subtract(c, a), lambda a, b: (a >= 0) & (b >= 0) & (a + b <= 1))


def block(center, size, degrees):
    """Six rectangles, turned about the upright axis."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    x, y, z = np.array([[c, 0, -s], [0, 1, 0], [s, 0, c]]) * np.array(size)[:, None]
    sides = []
    for one, two, across in ((x, y, z), (y, z, x), (z, x, y)):
        sides.append((quad(center + (across - one - two) / 2, one, two), 1))
        sides.append((quad(center - (across + one + two) / 2, one, two), -1))
    return nearest_of(sides)


def cone(bottom, height, r0, r1):
    """Upright. Tries the side and both ends, and keeps the first point that
    is really on the solid."""
    bottom = np.array(bottom, float)
    k = (r1 - r0) / height

    def hit(o, d):
        o = o - bottom
        flat_o, flat_d = o * [1, 0, 1], d * [1, 0, 1]
        r, w = r0 + k * o[:, 1], k * d[:, 1]
        a, b, c = dot(flat_d, flat_d) - w * w, dot(flat_o, flat_d) - r * w, dot(flat_o, flat_o) - r * r
        best, out = np.full(len(o), np.inf), np.zeros_like(o)
        with np.errstate(all="ignore"):
            root = np.sqrt(b * b - a * c)
            for t in ((-b - root) / a, (-b + root) / a):
                p = o + d * t[:, None]
                ok = (t > NEAR) & (t < best) & (p[:, 1] >= 0) & (p[:, 1] <= height)
                best[ok] = t[ok]
                out[ok] = (unit(p * [1, 0, 1]) - np.array([0, k, 0]))[ok]
            for level, radius, way in ((0, r0, -1.0), (height, r1, 1.0)):
                t = (level - o[:, 1]) / d[:, 1]
                p = o + d * t[:, None]
                ok = (t > NEAR) & (t < best) & (np.hypot(p[:, 0], p[:, 2]) <= radius)
                best[ok], out[ok] = t[ok], (0, way, 0)
        return best, out
    return hit


def nearest_of(parts):
    def hit(o, d):
        best, out = np.full(len(o), np.inf), np.zeros_like(o)
        for part, way in parts:
            t, n = part(o, d)
            closer = t < best
            best[closer], out[closer] = t[closer], n[closer] * way
        return best, out
    return hit


WHITE = (1, 1, 1)
PYRAMID = [(0.85, 0, 1.8), (1.45, 0, 1.05), (0.5, 0, 0.95)]
TOP = (0.95, 0.8, 1.25)
# Shape, kind, colour, roughness or index.
THINGS = [
    (floor(), MATT, (0.34, 0.31, 0.28), 0),
    (quad((-2.9, 0, -1.6), (3.4, 0, -1), (0, 2, 0)), METAL, (0.86, 0.88, 0.9), 0),
    (block((-1.75, 0.5, 0.2), (1, 1, 1), 28), MATT, (0.1, 0.25, 0.6), 0),
    (cone((2.05, 0, -0.7), 1.5, 0.45, 0.45), METAL, (0.95, 0.7, 0.3), 0.12),
    (cone((0.75, 0, -1.3), 1.7, 0.6, 0), MATT, (0.9, 0.45, 0.08), 0),
    (cone((2, 0, 1.5), 0.55, 0.25, 0.4), METAL, (0.8, 0.45, 0.35), 0.3),
    (ball((-0.1, 0.65, 0.6), 0.65), GLASS, WHITE, 1.5),
    *[(triangle(PYRAMID[i], PYRAMID[i - 2], TOP), MATT, (0.7, 0.12, 0.08), 0) for i in range(3)],
    *[(ball((-1.2 - 0.8 * i, 0.16, 3.2 - 1.8 * i), 0.16), MATT, (0.8, 0.75 - 0.1 * i, 0.15 + 0.1 * i), 0)
      for i in range(7)],
]
kinds = np.array([thing[1] for thing in THINGS])
colors = np.array([thing[2] for thing in THINGS], float)
extra = np.array([thing[3] for thing in THINGS], float)

FROM, TO = np.array([0.6, 2.1, 7.4]), np.array([0, 0.72, 0])
FIELD, LENS, FOCUS = 30, 0.09, 6.9


def first_hit(origin, direction):
    best = np.full(len(origin), np.inf)
    which = np.full(len(origin), -1)
    normal = np.zeros_like(origin)
    for number, (shape, *_) in enumerate(THINGS):
        t, out = shape(origin, direction)
        seen = t < best
        best[seen], which[seen], normal[seen] = t[seen], number, out[seen]
    return best, which, normal


def matt(normal, random):
    """Even points on a disc, lifted up to the half ball above it."""
    a, b = random.random((2, len(normal)))
    side = np.where(np.abs(normal[:, :1]) > 0.7, [[0.0, 1, 0]], [[1.0, 0, 0]])
    one = unit(np.cross(normal, side))
    two = np.cross(normal, one)
    r, angle = np.sqrt(a), 2 * np.pi * b
    return (one * (r * np.cos(angle))[:, None] + two * (r * np.sin(angle))[:, None]
            + normal * np.sqrt(1 - a)[:, None])


def glass(d, normal, entering, index, random):
    """Works with the angles themselves instead of their cosines."""
    n = np.where(entering, index, 1 / index)
    angle = np.arccos(np.clip(-dot(d, normal), 1e-9, 1))
    sine = np.sin(angle) / n
    total = sine >= 1
    beyond = np.arcsin(np.minimum(sine, 1))
    minus, plus = angle - beyond, angle + beyond
    with np.errstate(all="ignore"):
        share = (np.sin(minus) ** 2 / np.sin(plus) ** 2 + np.tan(minus) ** 2 / np.tan(plus) ** 2) / 2
    straight = angle < 1e-4
    share[straight] = ((n - 1) / (n + 1))[straight] ** 2
    mirrored = total | (random.random(len(d)) < share)
    sideways = d + normal * np.cos(angle)[:, None]
    length = np.linalg.norm(sideways, axis=1, keepdims=True)
    sideways = np.divide(sideways, length, out=np.zeros_like(sideways), where=length > 1e-12)
    through = sideways * np.sin(beyond)[:, None] - normal * np.cos(beyond)[:, None]
    return np.where(mirrored[:, None], d + 2 * normal * np.cos(angle)[:, None], through)


def draw(job):
    seed, rays = job
    random = np.random.default_rng(seed)
    top = math.tan(math.radians(FIELD / 2))
    total, squares = np.zeros((2, HEIGHT * WIDTH, 3))
    ahead = unit(TO - FROM)
    right = unit(np.array([-ahead[2], 0, ahead[0]]))
    up_there = unit(np.array([0, 1, 0]) - ahead * ahead[1])
    pixel_x, pixel_y = np.meshgrid(np.arange(WIDTH), np.arange(HEIGHT))
    for _ in range(rays):
        x = (pixel_x.ravel() + random.random(WIDTH * HEIGHT) - WIDTH / 2) / (HEIGHT / 2) * top
        y = (HEIGHT / 2 - pixel_y.ravel() - random.random(WIDTH * HEIGHT)) / (HEIGHT / 2) * top
        # Each ray runs from a place on the lens to a place in the plane of focus.
        aim = FROM + FOCUS * (ahead + x[:, None] * right + y[:, None] * up_there)
        edge = random.normal(size=(len(x), 2))
        edge *= LENS * np.sqrt(random.random((len(x), 1))) / np.linalg.norm(edge, axis=1, keepdims=True)
        o = FROM + edge[:, :1] * right + edge[:, 1:] * up_there
        d = unit(aim - o)
        share = np.ones_like(d)
        light = np.zeros_like(d)
        alive = np.arange(len(d))
        for _ in range(51):
            t, which, normal = first_hit(o, d)
            sky = which < 0
            up = (d[sky, 1:2] + 1) / 2
            light[alive[sky]] = share[sky] * ((1 - up) + up * np.array([0.5, 0.7, 1.0]))
            go = ~sky
            alive, share, d, t, which, o, normal = alive[go], share[go], d[go], t[go], which[go], o[go], normal[go]
            if not len(alive):
                break
            o = o + d * t[:, None]
            normal = unit(normal)
            entering = dot(normal, d) < 0
            normal = np.where(entering[:, None], normal, -normal)
            share = share * colors[which]
            new = np.empty_like(d)
            kind = kinds[which]
            m = kind == MATT
            new[m] = matt(normal[m], random)
            m = kind == GLASS
            new[m] = glass(d[m], normal[m], entering[m], extra[which][m], random)
            m = kind == METAL
            blur = unit(random.normal(size=(m.sum(), 3))) * extra[which][m][:, None]
            new[m] = d[m] - 2 * normal[m] * dot(d[m], normal[m])[:, None] + blur
            d = unit(new)
            keep = (kind != METAL) | (dot(d, normal) > 0)
            alive, share, d, o = alive[keep], share[keep], d[keep], o[keep]
        total += light
        squares += light**2
    return total, squares


if __name__ == "__main__":
    png, ppm = (np.asarray(Image.open(name).convert("RGB")) for name in sys.argv[1:3])
    print(f"PNG and PPM hold the same picture: {np.array_equal(png, ppm)}")
    square = png.shape[0] // HEIGHT
    assert png.shape == (HEIGHT * square, WIDTH * square, 3)
    code = png / 255
    linear = np.where(code <= 0.04045, code / 12.92, ((code + 0.055) / 1.055) ** 2.4)
    program = linear.reshape(HEIGHT, square, WIDTH, square, 3).mean(axis=(1, 3))

    with Pool(PROCESSES) as pool:
        parts = pool.map(draw, [(seed, RAYS // PROCESSES) for seed in range(PROCESSES)])
    rays = RAYS // PROCESSES * PROCESSES
    total, squares = (sum(p[i] for p in parts).reshape(HEIGHT, WIDTH, 3) for i in (0, 1))
    here = total / rays
    # How far off this picture is by chance; the program's has many more rays.
    chance = np.sqrt(np.maximum(squares / rays - here**2, 0) / rays)
    difference = program - here
    print(f"{WIDTH} by {HEIGHT} squares, {rays} rays each here")
    print(f"average light: program {program.mean():.5f}, here {here.mean():.5f}, "
          f"difference {difference.mean():+.5f}, by chance about {np.sqrt((chance.sum(axis=2)**2).sum()) / chance.size:.5f}")
    noisy = chance > 0.002
    ratio = difference[noisy] / chance[noisy]
    print(f"where chance plays a part ({noisy.mean():.0%}): differences are {ratio.std():.2f} times what chance explains, largest {np.abs(ratio).max():.1f} times")
    print(f"elsewhere: largest difference {np.abs(difference[~noisy]).max():.4f} of 1")
    worst = np.abs(difference).max(axis=2)
    print("largest differences (row, column):", [(int(i // WIDTH), int(i % WIDTH), round(float(worst.flat[i]), 3)) for i in np.argsort(-worst.ravel())[:5]])
    # Rounding to 256 steps moves whole areas of the floor by up to 0.002, so
    # the averages differ by a little more than chance.
    code = np.where(here <= 0.0031308, here * 12.92, 1.055 * here ** (1 / 2.4) - 0.055)
    print(f"a step of the files is {(2.4 / 1.055 / 255 * ((code + 0.055) / 1.055) ** 1.4).mean():.4f} of 1 on average")
