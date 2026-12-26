"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal: configs, headers of ADTS,
and sections of spectral lines, which are a book, how many lines, the first bit, and the bits."""

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from tables import BOOKS, codewords

random.seed(1)


def packed(bits):
    """Text of bits as bytes, with zeros after them."""
    bits += "0" * (-len(bits) % 8)
    return bytes(int(bits[at : at + 8], 2) for at in range(0, len(bits), 8))


def fields(*pairs):
    return "".join(f"{value:0{count}b}" for value, count in pairs)


def rate(index):
    return fields((index, 4)) if index < 15 else fields((15, 4), (random.choice([0, 22_050, 44_100, 96_000, 96_001]), 24))


def program(front, side, back, lfe, data=0, coupling=0, mixdown=False, comment=0, start=0):
    bits = fields((1, 4), (1, 2), (4, 4), (front, 4), (side, 4), (back, 4), (lfe, 2), (data, 3), (coupling, 4))
    bits += "1000110010101" if mixdown else "000"
    for count in (front, side, back):
        bits += "".join(random.choice("01") + "0000" for _ in range(count))
    bits += "0000" * (lfe + data) + "00000" * coupling
    bits += "0" * (-(start + len(bits)) % 8)
    return bits + fields((comment, 8)) + "10101010" * comment


def config(object=2, index=4, channels=2, outer=None, extended=None, special="000", element=None):
    bits = "" if outer is None else fields((outer, 5)) + rate(index) + fields((channels, 4)) + rate(extended)
    bits += fields((object, 5)) if object < 31 else fields((31, 5), (object - 32, 6))
    if outer is None:
        bits += rate(index) + fields((channels, 4))
    bits += special
    return bits + (program(**element, start=len(bits)) if element else "")


def trailing(index, tail, object=5, sync=0x2B7):
    return fields((sync, 11), (object, 5), (1, 1)) + rate(index) + tail


LONG_PS = fields((0x548, 11))
CONFIGS = [
    *(config(index=index) for index in range(16)),
    *(config(channels=channels) for channels in range(1, 16)),
    *(config(index=index, channels=1) for index in (3, 6, 7)),
    # A mono core whose program is of one element.
    *(config(outer=outer, index=7, extended=4, channels=channels) for outer in (5, 29) for channels in (1, 2, 6)),
    *(config(outer=5, index=index, extended=extended) for index, extended in ((3, 3), (6, 3), (6, 4), (15, 15), (7, 13))),
    *(config(object=object) for object in (1, 5, 23, 39, 42)),
    config(special="100"),
    config(special="01" + "0" * 14 + "0"),
    config(special="001"),
    # As MP4Box writes parametric stereo: 48 bits, of which the last is part of the sync.
    config(index=7, channels=1) + trailing(4, LONG_PS),
    config(index=7, channels=1) + trailing(4, LONG_PS + "1"),
    config(index=7, channels=1) + trailing(4, LONG_PS + "0"),
    config(index=7, channels=1) + trailing(4, fields((0x549, 11)) + "1"),
    config(index=7, channels=2) + trailing(4, LONG_PS + "1"),
    config(index=7, channels=2) + trailing(4, ""),
    config(index=7) + trailing(4, "", object=22),
    config(index=7) + trailing(4, "", sync=0x2B6),
    config(index=7) + fields((0x2B7, 11), (5, 5), (0, 1)),
    config(index=4) + fields((0x2B7, 11), (5, 5), (0, 1)),
    config(index=4) + "0" * 40,
]
ELEMENTS = [
    dict(front=1, side=0, back=0, lfe=0),
    dict(front=2, side=1, back=1, lfe=1),
    dict(front=0, side=0, back=0, lfe=0),
    dict(front=1, side=0, back=1, lfe=1, data=2, mixdown=True, comment=3),
    dict(front=1, side=0, back=0, lfe=0, coupling=1),
    dict(front=15, side=15, back=15, lfe=3),
]
CONFIGS += [config(channels=0, element=element) for element in ELEMENTS]
CONFIGS.append(config(outer=29, index=7, extended=4, channels=0, element=ELEMENTS[0]))
for bits in CONFIGS:
    print(packed(bits).hex())
for bits in random.sample(CONFIGS, 12):
    data = packed(bits)
    print(data[: random.randrange(len(data))].hex())
print(bytes(1025).hex())


def header(sync=0xFFF, layer=0, absent=1, profile=1, index=4, channels=2, size=200, more=0):
    return fields((sync, 12), (0, 1), (layer, 2), (absent, 1), (profile, 2), (index, 4), (0, 1), (channels, 3), (0, 4)) + fields(
        (size, 13), (0x7FF, 11), (more, 2)
    )


for options in [
    *(dict(channels=it) for it in range(8)),
    *(dict(index=it) for it in range(16)),
    *(dict(absent=absent, more=more) for absent in (0, 1) for more in range(4)),
    dict(sync=0xFFE), dict(layer=1), dict(profile=0), dict(profile=2), dict(size=6), dict(size=7), dict(size=8, absent=0),
    dict(index=7, channels=1),
    dict(size=8191),
]:
    data = packed(header(**options))
    print((data + bytes(8)).hex())
    if options.get("absent") == 0 or random.random() < 0.2:
        print(data.hex())
print(packed(header())[:6].hex())


def section(book, words, first=0, short=0):
    """Codewords of a book with random signs and escapes, `short` of which the bits lack."""
    lines, bits = 0, "1" * first
    codes = codewords(book)
    count, base = (4, 3) if book <= 4 else (2, {5: 9, 6: 9, 7: 8, 8: 8, 9: 13, 10: 13, 11: 17}[book])
    for index in words:
        bits += codes[index]
        digits = [index // base**it % base for it in reversed(range(count))]
        if book not in (1, 2, 5, 6):
            bits += "".join(random.choice("01") for it in digits if it != 0)
        for digit in digits:
            if book == 11 and digit == 16:
                ones = random.choice([0, 1, 3, 8, 9])
                bits += "1" * ones + "0" + "".join(random.choice("01") for _ in range(ones + 4))
        lines += count
    data = packed(bits)
    return bytes([book, lines, first]) + data[: len(data) - short]


for book in BOOKS:
    indexes = list(codewords(book))
    for _ in range(12):
        # A stream has the short codes most of the time, and only longer ones reach the slow path.
        words = random.sample(indexes[: random.choice([4, 20, len(indexes)])], 4) + random.choices(indexes, k=random.randrange(20))
        print(section(book, words, first=random.randrange(8), short=random.choice([0, 0, 1])).hex())
    longest = max(indexes, key=lambda it: len(codewords(book)[it]))
    print(section(book, [longest] * 8).hex())
for data in (b"", b"\1\4", b"\0\4\0\0", b"\x0c\4\0\0", b"\1\3\0\0", b"\7\1\0\0", b"\1\4\x09\0", b"\1\4\xff\0", b"\1\0\0"):
    print(data.hex())
for _ in range(200):
    size = random.choice([1, 2, 7, 8, 9, 20, 60])
    print(bytes([random.randrange(1, 12), 4 * random.randrange(1, 40), random.randrange(9), *random.randbytes(size)]).hex())
