"""Draws the sample scene a second time and compares it with the program's.

    cargo run --release -- picture.png
    cargo run --release -- picture.ppm
    python3 tools/compare/picture.py picture.png picture.ppm

Needs Python 3 with NumPy and Pillow. Nothing here comes from the Rust code:
the scene is written out again from its description, a ray meets a sphere by
the textbook formula, and each pixel is a regular grid of 10 by 10 rays.
Pillow reads both files, so this also checks that they are proper files.
"""

import math
import sys

import numpy as np
from PIL import Image

GRID = 10
png, ppm = (np.asarray(Image.open(name).convert("RGB")).astype(int) for name in sys.argv[1:3])
height, width = png.shape[:2]
print(f"{width} by {height}; PNG and PPM hold the same picture: {np.array_equal(png, ppm)}")

spheres = [(0, -1001, -6, 1000), (0, 0, -6, 1)]
for i in range(14):
    angle = 2 * math.pi * (i + 0.5) / 14
    r = 0.2 if i % 2 else 0.32
    spheres.append((2.1 * math.cos(angle), r - 1, 2.1 * math.sin(angle) - 6, r))

top = math.tan(math.radians(20))
light = np.zeros((height, width, 3))
hits = np.zeros((height, width, GRID * GRID), dtype=int)
for k in range(GRID * GRID):
    px = np.arange(width) + (k % GRID + 0.5) / GRID
    py = np.arange(height) + (k // GRID + 0.5) / GRID
    x, y = np.meshgrid((px - width / 2) / (height / 2) * top, (height / 2 - py) / (height / 2) * top)
    d = np.stack([x, y, -np.ones_like(x)], axis=-1)
    d /= np.linalg.norm(d, axis=-1, keepdims=True)
    up = (d[..., 1:2] + 1) / 2
    color = (1 - up) + up * np.array([0.5, 0.7, 1.0])
    nearest = np.full((height, width), np.inf)
    for number, (cx, cy, cz, r) in enumerate(spheres, 1):
        c = np.array([cx, cy, cz])
        half = d @ c
        under_root = half**2 - (c @ c - r * r)
        t = half - np.sqrt(np.maximum(under_root, 0))
        seen = (under_root > 0) & (t > 0) & (t < nearest)
        nearest[seen] = t[seen]
        hits[..., k][seen] = number
        normal = (d[seen] * t[seen][:, None] - c) / r
        color[seen] = normal / 2 + 0.5
    light += color / GRID**2

srgb = np.where(light <= 0.0031308, 12.92 * light, 1.055 * light ** (1 / 2.4) - 0.055)
other = np.round(srgb * 255).astype(int)
difference = np.abs(png - other).max(axis=-1)
mixed = (hits != hits[..., :1]).any(axis=-1)
# The random rays of a neighbouring pixel can touch an edge that the grid just
# misses, so the pixels around an edge count with it.
edge = np.zeros_like(mixed)
for down in (-1, 0, 1):
    for right in (-1, 0, 1):
        edge |= np.roll(mixed, (down, right), axis=(0, 1))
print(f"{(~edge).mean():.1%} of the pixels are away from any edge: largest difference {difference[~edge].max()} of 255")
print(f"{edge.mean():.1%} are at an edge: average difference {difference[edge].mean():.1f}, largest {difference[edge].max()}")
print(f"average of all differences with their sign: {(png - other).mean():.4f}")
