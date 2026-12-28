"""Draws a scene a second time and compares it with the program's picture.

    cargo run --release -- scenes/room.txt picture.png 1000
    python3 tools/compare/picture.py scenes/room.txt picture.png [rays] [processes]

Needs Python 3 with NumPy and Pillow, and takes a few minutes. Nothing here
comes from the Rust code, not even the reader of the scene, which knows only
what the scenes here use: upright cones and cylinders, blocks turned about the
upright axis, and pictures on quads. The physics is worked out in other ways
where there are any (see the comments). This picture is small, 96 squares
wide, each of them some pixels of the program's picture. Both are partly
chance, so the question is whether they differ by more than chance allows.
"""

import math
import re
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

SCENE, PICTURE = sys.argv[1:3]
RAYS = int(sys.argv[3]) if len(sys.argv) > 3 else 2000
PROCESSES = int(sys.argv[4]) if len(sys.argv) > 4 else 4
WIDTH = 96


def to_light(code):
    return np.where(code <= 0.04045, code / 12.92, ((code + 0.055) / 1.055) ** 2.4)


def unit(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True)


def dot(a, b):
    return np.einsum("ij,ij->i", a, b)


# Each shape gives a function from rays to the distance of the first hit
# (infinite if there is none) and the direction out, whatever its length.
# Directions of rays have length 1.
NEAR = 1e-5


def plane(point, out):
    point, out = np.array(point), np.array(out)

    def hit(o, d):
        with np.errstate(all="ignore"):
            t = (point - o) @ out / (d @ out)
        return np.where(t > NEAR, t, np.inf), np.broadcast_to(out, d.shape)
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


# Reading the scene


def words(line):
    found = re.findall(r'"([^"]*)"|(//.*)|([^\s"]+)', line)
    return [quoted or word for quoted, comment, word in found if not comment]


def read(path):
    """A list of blocks: the words of the first line, and what stands below by
    key. Every key keeps a list, since blocks can be turned more than once."""
    blocks = []
    for line in Path(path).read_text().splitlines():
        if parts := words(line):
            if line[0].isspace():
                blocks[-1][1].setdefault(parts[0], []).append(parts[1:])
            else:
                blocks.append((parts, {}))
    return blocks


def color(parts):
    """Takes a colour from the front of the list."""
    if parts[0].startswith("#"):
        code = parts.pop(0)
        return to_light(np.array([int(code[i:i + 2], 16) for i in (1, 3, 5)]) / 255)
    return np.array([float(parts.pop(0)) for _ in range(3)])


def texture(parts, folder):
    """A function from points, directions out and the thing's block to colours."""
    parts = list(parts)
    kind = parts[0]
    if kind == "picture":
        file = np.asarray(Image.open(folder / parts[1]).convert("RGB")) / 255
        across, up = map(float, parts[2:] or (1, 1))
        return lambda p, n, thing: photo(to_light(file), across, up, p, thing)
    if kind not in ("checks", "marble"):
        plain = color(parts)
        return lambda p, n, thing: np.broadcast_to(plain, p.shape)
    parts.pop(0)
    one, two, size = color(parts), color(parts), float(parts.pop(0))
    if kind == "checks":
        def checks(p, n, thing):
            odd = np.floor(p / size - unit(n) * 1e-4).sum(axis=1) % 2 == 1
            return np.where(odd[:, None], two, one)
        return checks
    return lambda p, n, thing: one + (two - one) * vein(p / size)[:, None]


def photo(file, across, up, p, thing):
    """On a quad. Finds the place by least squares and mixes the four nearest
    pixels."""
    corner, u, v = (np.array(thing[key][0], float) for key in ("corner", "right", "up"))
    place = np.linalg.lstsq(np.array([u, v]).T, (p - corner).T, rcond=None)[0]
    height, width = file.shape[:2]
    x = (place[0] * across) % 1 * width - 0.5
    y = (1 - (place[1] * up) % 1) * height - 0.5
    left, over = np.floor(x), np.floor(y)
    mixed = np.zeros_like(p)
    for i in (0, 1):
        for j in (0, 1):
            part = np.abs(1 - i - (x - left)) * np.abs(1 - j - (y - over))
            column = np.clip(left + i, 0, width - 1).astype(int)
            row = np.clip(over + j, 0, height - 1).astype(int)
            mixed += part[:, None] * file[row, column]
    return mixed


def shuffle(z):
    """The number that SplitMix64 gives for a seed."""
    z = z + np.uint64(0x9E3779B97F4A7C15)
    z = (z ^ (z >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
    z = (z ^ (z >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
    return z ^ (z >> np.uint64(31))


CLIMBS = np.array(
    [(x, y, 0) for y in (1, -1) for x in (1, -1)]
    + [(x, 0, z) for z in (1, -1) for x in (1, -1)]
    + [(0, y, z) for z in (1, -1) for y in (1, -1)])


def noise(p):
    cell = np.floor(p)
    place = p - cell
    share = place**3 * (place * (place * 6 - 15) + 10)
    total = np.zeros(len(p))
    for corner in np.ndindex(2, 2, 2):
        number = (cell + corner).astype(np.int64).astype(np.uint64)
        mixed = np.zeros(len(p), np.uint64)
        for axis in range(3):
            mixed = shuffle(mixed ^ number[:, axis])
        climb = CLIMBS[(mixed % np.uint64(12)).astype(int)]
        weight = np.where(np.array(corner) == 1, share, 1 - share).prod(axis=1)
        total += weight * dot(climb, place - corner)
    return total


def vein(p):
    start = p + np.array([0.37, 0.11, 0.73])
    folds = sum(np.abs(noise(start * 2**i)) / 2**i for i in range(5))
    sheet = p @ np.array([0.6, 0.64, 0.48]) + 1.2 * folds
    return (1 - np.abs(np.sin(np.pi * sheet))) ** 3


# A shape as a function of rays, and for lamps the size of the surface too.


def shape(kind, given):
    def numbers(key, *usual):
        return np.array(given.get(key, [usual])[0], float)

    def number(key, *usual):
        return float(numbers(key, *usual)[0])

    if kind == "sphere":
        radius = number("radius")
        return ball(numbers("center", 0, 0, 0), radius), 4 * math.pi * radius**2
    if kind == "plane":
        return plane(numbers("point", 0, 0, 0), numbers("out", 0, 1, 0)), None
    if kind == "quad":
        u, v = numbers("right"), numbers("up")
        return quad(numbers("corner"), u, v), np.linalg.norm(np.cross(u, v))
    if kind == "triangle":
        return triangle(numbers("a"), numbers("b"), numbers("c")), None
    if kind == "block":
        turns = [list(map(float, turn)) for turn in given.get("turn", [])]
        assert all(turn[:3] == [0, 1, 0] for turn in turns)
        return block(numbers("center", 0, 0, 0), numbers("size"), sum(turn[3] for turn in turns)), None
    assert kind in ("cylinder", "cone"), kind
    bottom, rise = numbers("bottom"), numbers("top") - numbers("bottom")
    assert rise[0] == rise[2] == 0 and rise[1] > 0
    radius = number("radius")
    top = radius if kind == "cylinder" else number("top_radius", 0)
    return cone(bottom, rise[1], radius, top), None


BLOCKS = read(SCENE)
MATERIALS = {first[1]: (first[2], given) for first, given in BLOCKS if first[0] == "material"}


def only(name):
    return next((given for first, given in BLOCKS if first[0] == name), {})


def setting(block, key, *usual):
    return np.array(only(block).get(key, [usual])[0], float)


SIZE = setting("picture", "size", 960, 540).astype(int)
HEIGHT = int(WIDTH * SIZE[1] // SIZE[0])
BOUNCES = int(setting("picture", "bounces", 50)[0])
FROM, TO = setting("camera", "from", 0, 0, 0), setting("camera", "to", 0, 0, -1)
UP = setting("camera", "up", 0, 1, 0)
FIELD, LENS = setting("camera", "view", 60)[0], setting("camera", "lens", 0)[0]
FOCUS = setting("camera", "focus", np.linalg.norm(TO - FROM))[0]
BELOW, ABOVE = setting("sky", "below", 1, 1, 1), setting("sky", "above", 0.5, 0.7, 1)

MATT, METAL, GLASS, LIGHT = KINDS = "matt", "metal", "glass", "light"
# For each thing: its shape, its block, and a function that gives the colour.
THINGS, LAMPS = [], []
kinds, extra = [], []
for first, given in BLOCKS:
    if first[0] in ("picture", "camera", "sky", "material"):
        continue
    kind, about = MATERIALS[given["material"][0][0]]
    hit, area = shape(first[0], given)
    if kind == LIGHT:
        LAMPS.append((first[0], given, hit, area, color(list(about["color"][0]))))
    THINGS.append((hit, given, texture(about.get("color", [["1", "1", "1"]])[0], Path(SCENE).parent)))
    kinds.append(KINDS.index(kind))
    extra.append(float(about.get("roughness", about.get("index", [[1.5 if kind == GLASS else 0]]))[0][0]))
kinds, extra = np.array(kinds), np.array(extra)
powers = np.array([color.sum() * area for *_, area, color in LAMPS])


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


def towards_lamps(o, random):
    """Directions to random places on the lamps, the brighter the more often."""
    which = random.choice(len(LAMPS), len(o), p=powers / powers.sum())
    target = np.empty_like(o)
    for number, (kind, given, *_) in enumerate(LAMPS):
        m = which == number
        if kind == "sphere":
            target[m] = (np.array(given.get("center", [(0, 0, 0)])[0], float)
                         + unit(random.normal(size=(m.sum(), 3))) * float(given["radius"][0][0]))
        else:
            corner, u, v = (np.array(given[key][0], float) for key in ("corner", "right", "up"))
            target[m] = corner + random.random((m.sum(), 1)) * u + random.random((m.sum(), 1)) * v
    return unit(target - o)


def lamp_density(o, d):
    """The chance that `towards_lamps` picks a direction, for each unit of
    solid angle. All places on lamps along the ray count, seen or not."""
    total = np.zeros(len(o))
    for (_, _, hit, area, _), power in zip(LAMPS, powers / powers.sum()):
        start, far = o, np.zeros(len(o))
        for _ in range(2):
            t, normal = hit(start, d)
            there = np.isfinite(t)
            far = far + np.where(there, t, 0)
            slant = np.abs(dot(unit(np.where(there[:, None], normal, 1)), d))
            total += np.where(there, power * far**2 / (area * np.maximum(slant, 1e-12)), 0)
            start = o + d * far[:, None]
    return total


def draw(job):
    seed, rays = job
    random = np.random.default_rng(seed)
    top = math.tan(math.radians(FIELD / 2))
    total, squares = np.zeros((2, HEIGHT * WIDTH, 3))
    ahead = unit(TO - FROM)
    up_there = unit(UP - ahead * (UP @ ahead))
    right = np.cross(ahead, up_there)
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
        for _ in range(BOUNCES + 1):
            t, which, normal = first_hit(o, d)
            sky = which < 0
            up = (d[sky, 1:2] + 1) / 2
            light[alive[sky]] = share[sky] * ((1 - up) * BELOW + up * ABOVE)
            for number, kind in enumerate(kinds):
                if KINDS[kind] == LIGHT:
                    m = which == number
                    light[alive[m]] = share[m] * color(list(MATERIALS[THINGS[number][1]["material"][0][0]][1]["color"][0]))
            go = ~sky & (kinds[which] != KINDS.index(LIGHT))
            alive, share, d, t, which, o, normal = alive[go], share[go], d[go], t[go], which[go], o[go], normal[go]
            if not len(alive):
                break
            o = o + d * t[:, None]
            normal = unit(normal)
            entering = dot(normal, d) < 0
            normal = np.where(entering[:, None], normal, -normal)
            share = share.copy()
            for number, (_, given, colors) in enumerate(THINGS):
                m = which == number
                if m.any():
                    out = np.where(entering[m, None], normal[m], -normal[m])
                    share[m] *= colors(o[m], out, given)
            new = np.empty_like(d)
            kind = kinds[which]
            m = kind == KINDS.index(MATT)
            new[m] = matt(normal[m], random)
            if LAMPS and m.any():
                # Half of the rays go to the lamps instead. The program sends
                # both kinds and adds them up; here each ray is only one of
                # them, and counts by how likely both together make its way.
                there = towards_lamps(o[m], random)
                new[m] = np.where(random.random((m.sum(), 1)) < 0.5, there, new[m])
                by_cosine = np.maximum(dot(new[m], normal[m]), 0) / np.pi
                either = (by_cosine + lamp_density(o[m], new[m])) / 2
                share[m] *= (by_cosine / np.maximum(either, 1e-300))[:, None]
            m = kind == KINDS.index(GLASS)
            new[m] = glass(d[m], normal[m], entering[m], extra[which][m], random)
            m = kind == KINDS.index(METAL)
            blur = unit(random.normal(size=(m.sum(), 3))) * extra[which][m][:, None]
            new[m] = d[m] - 2 * normal[m] * dot(d[m], normal[m])[:, None] + blur
            d = unit(new)
            keep = (kind == KINDS.index(GLASS)) | (dot(d, normal) > 0)
            # A ray that has little left ends by chance, and the others count more.
            chance = np.minimum(share.max(axis=1) * 5, 1)
            keep &= random.random(len(d)) < chance
            share = share / np.maximum(chance, 1e-300)[:, None]
            alive, share, d, o = alive[keep], share[keep], d[keep], o[keep]
        total += light
        squares += light**2
    return total, squares


if __name__ == "__main__":
    file = np.asarray(Image.open(PICTURE).convert("RGB"))
    square = file.shape[1] // WIDTH
    assert file.shape == (HEIGHT * square, WIDTH * square, 3)
    program = to_light(file / 255).reshape(HEIGHT, square, WIDTH, square, 3).mean(axis=(1, 3))
    # What is brighter than white was cut off in the file.
    whole = (file < 255).all(axis=2).reshape(HEIGHT, square, WIDTH, square).all(axis=(1, 3))

    with Pool(PROCESSES) as pool:
        parts = pool.map(draw, [(seed, RAYS // PROCESSES) for seed in range(PROCESSES)])
    rays = RAYS // PROCESSES * PROCESSES
    total, squares = (sum(p[i] for p in parts).reshape(HEIGHT, WIDTH, 3) for i in (0, 1))
    here = total / rays
    # How far off this picture is by chance; the program's has many more rays.
    chance = np.sqrt(np.maximum(squares / rays - here**2, 0) / rays)
    program, here, chance = program[whole], here[whole], chance[whole]
    difference = program - here
    print(f"{WIDTH} by {HEIGHT} squares, {rays} rays each here, {whole.mean():.0%} of the squares have no white and are compared")
    print(f"average light: program {program.mean():.5f}, here {here.mean():.5f}, "
          f"difference {difference.mean():+.5f}, by chance about {np.sqrt((chance.sum(axis=1)**2).sum()) / chance.size:.5f}")
    noisy = chance > 0.002
    ratio = difference[noisy] / chance[noisy]
    print(f"where chance plays a part ({noisy.mean():.0%}): differences are {ratio.std():.2f} times what chance explains, largest {np.abs(ratio).max():.1f} times")
    print(f"elsewhere: largest difference {np.abs(difference[~noisy]).max(initial=0):.4f} of 1")
    worst, places = np.abs(difference).max(axis=1), np.argwhere(whole)
    print("largest differences (row, column):", [(*places[i].tolist(), round(float(worst[i]), 3)) for i in np.argsort(-worst)[:5]])
    # Rounding to 256 steps moves whole areas of the floor by up to 0.002, so
    # the averages differ by a little more than chance.
    code = np.where(here <= 0.0031308, here * 12.92, 1.055 * here ** (1 / 2.4) - 0.055)
    print(f"a step of the files is {(2.4 / 1.055 / 255 * ((code + 0.055) / 1.055) ** 1.4).mean():.4f} of 1 on average")
