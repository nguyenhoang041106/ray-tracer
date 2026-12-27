"""Draws the sample scene a second time and compares it with the program's.

    cargo run --release -- picture.png 500
    cargo run --release -- picture.ppm 500
    python3 tools/compare/picture.py picture.png picture.ppm [rays] [processes]

Needs Python 3 with NumPy and Pillow, and takes about half a minute. Nothing here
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
# x, z, radius, kind, colour, roughness or index; all stand on y = -1.
BALLS = [
    (0, -6, 1, GLASS, (1, 1, 1), 1.5),
    (-2.25, -6.3, 1, METAL, (1, 0.71, 0.29), 0.12),
    (2.25, -6.3, 1, MATT, (0.65, 0.05, 0.05), 0),
    (-1.15, -4.7, 0.3, MATT, (0.03, 0.35, 0.38), 0),
    (-0.4, -4.3, 0.2, METAL, (0.95, 0.93, 0.88), 0),
    (0.35, -4.5, 0.25, MATT, (0.8, 0.5, 0.04), 0),
    (1.15, -4.6, 0.32, GLASS, (1, 1, 1), 1.5),
    (1.85, -4.7, 0.2, MATT, (0.05, 0.13, 0.5), 0),
    (-1.9, -4.5, 0.18, GLASS, (1, 1, 1), 1.5),
    (-0.95, -8.6, 0.5, MATT, (0.3, 0.1, 0.45), 0),
    (0.9, -8.8, 0.55, METAL, (0.95, 0.64, 0.54), 0.35),
    (-3.6, -8.4, 0.6, MATT, (0.12, 0.4, 0.08), 0),
    (3.7, -8.2, 0.6, METAL, (0.95, 0.93, 0.88), 0.05),
    (0.05, -10.5, 0.7, MATT, (0.75, 0.75, 0.75), 0),
]
centers = np.array([(x, r - 1, z) for x, z, r, *_ in BALLS] + [(0, -1001, -6), (0, 0, -6)], float)
radii = np.array([b[2] for b in BALLS] + [1000, 0.88], float)
kinds = np.array([b[3] for b in BALLS] + [MATT, GLASS])
colors = np.array([b[4] for b in BALLS] + [(0.38, 0.38, 0.4), (1, 1, 1)], float)
extra = np.array([b[5] for b in BALLS] + [0, 1 / 1.5], float)


def unit(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True)


def dot(a, b):
    return np.einsum("ij,ij->i", a, b)


def first_hit(origin, direction):
    """The textbook formula, with directions of length 1."""
    best = np.full(len(origin), np.inf)
    which = np.full(len(origin), -1)
    for number, (center, radius) in enumerate(zip(centers, radii)):
        to = center - origin
        half = dot(to, direction)
        root = half**2 - dot(to, to) + radius**2
        half_chord = np.sqrt(np.maximum(root, 0))
        t = np.where(half - half_chord > 1e-5, half - half_chord, half + half_chord)
        seen = (root > 0) & (t > 1e-5) & (t < best)
        best[seen], which[seen] = t[seen], number
    return best, which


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
    top = math.tan(math.radians(20))
    total, squares = np.zeros((2, HEIGHT * WIDTH, 3))
    pixel_x, pixel_y = np.meshgrid(np.arange(WIDTH), np.arange(HEIGHT))
    for _ in range(rays):
        x = (pixel_x.ravel() + random.random(WIDTH * HEIGHT) - WIDTH / 2) / (HEIGHT / 2) * top
        y = (HEIGHT / 2 - pixel_y.ravel() - random.random(WIDTH * HEIGHT)) / (HEIGHT / 2) * top
        d = unit(np.stack([x, y, -np.ones_like(x)], axis=1))
        o = np.zeros_like(d)
        share = np.ones_like(d)
        light = np.zeros_like(d)
        alive = np.arange(len(d))
        for _ in range(51):
            t, which = first_hit(o, d)
            sky = which < 0
            up = (d[sky, 1:2] + 1) / 2
            light[alive[sky]] = share[sky] * ((1 - up) + up * np.array([0.5, 0.7, 1.0]))
            go = ~sky
            alive, share, d, t, which, o = alive[go], share[go], d[go], t[go], which[go], o[go]
            if not len(alive):
                break
            o = o + d * t[:, None]
            normal = (o - centers[which]) / radii[which][:, None]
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
