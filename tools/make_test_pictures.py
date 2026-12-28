"""Makes the PNG files in tests/pictures, with Python's own zlib.

There is one for each kind of pixel that a PNG can hold. The rows use all
five filters in turn. Run it from the folder of the project; it needs nothing
but Python.
"""

import pathlib
import struct
import zlib

FOLDER = pathlib.Path("tests/pictures")
WIDTH, HEIGHT = 37, 23


def chunk(name, data):
    body = name + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))


def paeth(a, b, c):
    p = a + b - c
    _, _, best = min((abs(p - a), 0, a), (abs(p - b), 1, b), (abs(p - c), 2, c))
    return best


def filtered(rows, step):
    out = bytearray()
    above = bytes(len(rows[0]))
    for y, row in enumerate(rows):
        kind = y % 5
        out.append(kind)
        for i, value in enumerate(row):
            a = row[i - step] if i >= step else 0
            b = above[i]
            c = above[i - step] if i >= step else 0
            guess = [0, a, b, (a + b) // 2, paeth(a, b, c)][kind]
            out.append((value - guess) % 256)
        above = row
    return bytes(out)


def sample(x, y, channel, most):
    """The tests in tests/picture.rs know the same formula."""
    value = x * 7 + y * 13 + channel * 50 + x * y
    return (value * 251 if most > 255 else value) % (most + 1)


def packed(values, depth):
    """Puts a row of numbers into bytes, the first one in the highest bits."""
    bits = "".join(format(value, f"0{depth}b") for value in values)
    bits += "0" * (-len(bits) % 8)
    return bytes(int(bits[i : i + 8], 2) for i in range(0, len(bits), 8))


def png(kind, depth, channels, level=9, strategy=zlib.Z_DEFAULT_STRATEGY, pieces=1):
    most = 2**depth - 1
    rows = [
        packed(
            [sample(x, y, c, most) for x in range(WIDTH) for c in range(channels)],
            depth,
        )
        for y in range(HEIGHT)
    ]
    packer = zlib.compressobj(level, zlib.DEFLATED, 15, 9, strategy)
    data = packer.compress(filtered(rows, max(1, channels * depth // 8)))
    data += packer.flush()
    file = b"\x89PNG\r\n\x1a\n"
    file += chunk(b"IHDR", struct.pack(">IIBBBBB", WIDTH, HEIGHT, depth, kind, 0, 0, 0))
    file += chunk(b"tEXt", b"Comment\0something that a reader can skip")
    if kind == 3:
        colors = range(2**depth)
        file += chunk(
            b"PLTE", bytes(v for i in colors for v in (i, 255 - i, i * 3 % 256))
        )
    size = -(-len(data) // pieces)
    for i in range(0, len(data), size):
        file += chunk(b"IDAT", data[i : i + size])
    return file + chunk(b"IEND", b"")


def main():
    files = {}
    for depth in (1, 2, 4, 8, 16):
        files[f"gray-{depth}"] = png(0, depth, 1)
    for depth in (1, 2, 4, 8):
        files[f"palette-{depth}"] = png(3, depth, 1)
    for depth in (8, 16):
        files[f"rgb-{depth}"] = png(2, depth, 3)
        files[f"gray-alpha-{depth}"] = png(4, depth, 2)
        files[f"rgba-{depth}"] = png(6, depth, 4)
    # The three ways to compress a block, and data in many pieces.
    files["rgb-stored"] = png(2, 8, 3, level=0)
    files["rgb-fixed"] = png(2, 8, 3, strategy=zlib.Z_FIXED)
    files["rgb-pieces"] = png(2, 8, 3, pieces=9)
    FOLDER.mkdir(parents=True, exist_ok=True)
    for name, data in files.items():
        (FOLDER / f"{name}.png").write_bytes(data)
    print(f"{len(files)} files in {FOLDER}")


main()
