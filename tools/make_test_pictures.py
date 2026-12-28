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


def filtered(rows, step, first=0):
    out = bytearray()
    above = bytes(len(rows[0]))
    for y, row in enumerate(rows):
        kind = (first + y) % 5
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


def file(width, height, depth, kind, data, pieces=1):
    out = b"\x89PNG\r\n\x1a\n"
    out += chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, depth, kind, 0, 0, 0))
    out += chunk(b"tEXt", b"Comment\0something that a reader can skip")
    if kind == 3:
        colors = range(2**depth)
        out += chunk(
            b"PLTE", bytes(v for i in colors for v in (i, 255 - i, i * 3 % 256))
        )
    size = -(-len(data) // pieces)
    for i in range(0, len(data), size):
        out += chunk(b"IDAT", data[i : i + size])
    return out + chunk(b"IEND", b"")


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
    return file(WIDTH, HEIGHT, depth, kind, data, pieces)


def filters():
    """Numbers from 0 to 3, so that the last filter often has to choose
    between two that fit as well. The first row has that filter too."""
    rows = [
        bytes(sample(x, y, c, 3) for x in range(WIDTH) for c in range(3))
        for y in range(HEIGHT)
    ]
    return file(WIDTH, HEIGHT, 8, 2, zlib.compress(filtered(rows, 3, first=4)))


LENGTHS = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59]
LENGTHS += [67, 83, 99, 115, 131, 163, 195, 227, 258]
LENGTH_BITS = [0] * 8 + [i // 4 for i in range(4, 24)] + [0]
AWAY = [1, 2, 3, 4] + [((2 + i % 2) << (i // 2 - 1)) + 1 for i in range(4, 30)]
AWAY_BITS = [0] * 4 + [i // 2 - 1 for i in range(4, 30)]


def code_lengths(count, longest):
    """Lengths for so many codes that leave no code unused, from short ones
    to the longest."""
    lengths = [*range(1, longest + 1), longest]
    while len(lengths) < count:
        # Two codes that are longer by 1 take the place of the shortest.
        shortest = min(lengths)
        lengths.remove(shortest)
        lengths += [shortest + 1] * 2
    return sorted(lengths)


class Bits:
    """Numbers go in from the lowest bit on, codes from the highest."""

    def __init__(self):
        self.bits = []

    def number(self, value, count):
        self.bits += [value >> i & 1 for i in range(count)]

    def code(self, code):
        self.bits += [int(bit) for bit in code]

    def bytes(self):
        bits = self.bits + [0] * (-len(self.bits) % 8)
        return bytes(
            sum(bit << j for j, bit in enumerate(bits[i : i + 8]))
            for i in range(0, len(bits), 8)
        )


def codes(lengths):
    """The code for each symbol, by its length."""
    out, code, before = {}, 0, 0
    for length, symbol in sorted((n, i) for i, n in enumerate(lengths) if n):
        code <<= length - before
        out[symbol] = format(code, f"0{length}b")
        code, before = code + 1, length
    return out


def begin_block(bits, is_last, bytes_, copies):
    """A block with codes of its own, by their lengths."""
    order = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15]
    lengths = code_lengths(19, 7)
    lengths = [lengths[i * 7 % 19] for i in range(19)]
    bits.number(is_last, 1)
    bits.number(2, 2)
    bits.number(len(bytes_) - 257, 5)
    bits.number(len(copies) - 1, 5)
    bits.number(19 - 4, 4)
    for symbol in order:
        bits.number(lengths[symbol], 3)
    code = codes(lengths)
    todo = bytes_ + copies
    while todo:
        length = todo[0]
        run = next((i for i, n in enumerate(todo) if n != length), len(todo))
        if length == 0 and run >= 3:
            run = min(run, 138)
            bits.code(code[17 if run < 11 else 18])
            bits.number(run - (3 if run < 11 else 11), 3 if run < 11 else 7)
        elif run >= 4:
            run = min(run, 7)
            bits.code(code[length])
            bits.code(code[16])
            bits.number(run - 4, 2)
        else:
            run = 1
            bits.code(code[length])
        todo = todo[run:]


def copies():
    """One long row, packed by hand: with the shortest and the longest copy
    for each code, from the nearest and the farthest place for each, and with
    codes from 1 to 15 bits."""
    out, bits = bytearray(), Bits()
    lengths = [0] * 286
    used = [*range(20), *range(256, 286)]
    for symbol, length in zip(used, code_lengths(len(used), 15)):
        lengths[symbol] = length
    away = code_lengths(30, 15)
    begin_block(bits, 0, lengths, away)
    byte_codes, away_codes = codes(lengths), codes(away)

    def byte(value):
        out.append(value)
        bits.code(byte_codes[value])

    def copy(length, more, code, away_more):
        bits.code(byte_codes[257 + length])
        bits.number(more, LENGTH_BITS[length])
        bits.code(away_codes[code])
        bits.number(away_more, AWAY_BITS[code])
        start = len(out) - AWAY[code] - away_more
        assert start >= 0
        for i in range(LENGTHS[length] + more):
            out.append(out[start + i])

    byte(0)  # The filter of the row.
    turn = 0
    for code in range(30):
        for away_more in {0, 2 ** AWAY_BITS[code] - 1}:
            while len(out) < AWAY[code] + away_more:
                byte(len(out) * 7 % 20)
                if len(out) > 200:
                    copy(28, 0, 10, len(out) % 16)
            length = turn // 2 % 29
            most = 2 ** LENGTH_BITS[length] - 1
            # 258 has a code of its own.
            copy(length, min(most, 30) if turn % 2 else 0, code, away_more)
            byte(turn * 11 % 20)
            turn += 1
    bits.code(byte_codes[256])

    lengths = [0] * 257
    for i, length in enumerate(code_lengths(16, 15)):
        lengths[256 if i == 7 else i * 3] = length
    begin_block(bits, 1, lengths, [0])
    for symbol, code in codes(lengths).items():
        if symbol < 256:
            out.append(symbol)
            bits.code(code)
    bits.code(codes(lengths)[256])

    data = b"\x78\x01" + bits.bytes() + struct.pack(">I", zlib.adler32(out))
    assert zlib.decompress(data) == out
    return file(len(out) - 1, 1, 8, 0, data)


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
    files["rgb-filters"] = filters()
    files["gray-copies"] = copies()
    FOLDER.mkdir(parents=True, exist_ok=True)
    for name, data in files.items():
        (FOLDER / f"{name}.png").write_bytes(data)
    print(f"{len(files)} files in {FOLDER}")


main()
