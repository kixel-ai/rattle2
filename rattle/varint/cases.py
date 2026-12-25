"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is a byte with the form, 0 for QUIC's and 1 for leading ones, and then the bytes of a varint or a number of 64 bits,
the lowest first."""

import random

random.seed(1)

# Where either form takes another byte.
LIMITS = [6, 7, 14, 21, 28, 30, 35, 42, 49, 56, 62, 64]


def show(form, rest, *functions):
    """An input that these functions always have."""
    line = (bytes([form]) + rest).hex()
    print(line)
    for it in functions:
        print(it, line, "keep")


def behind(form, first):
    """How many bytes follow this one."""
    return (1 << (first >> 6)) - 1 if form == 0 else 8 - (first ^ 0xFF).bit_length()


print()
for form in (0, 1):
    for limit in LIMITS:
        for value in (2**limit - 1, 2**limit):
            show(form, (value % 2**64).to_bytes(8, "little"), "size", "written")
    show(form, bytes(8))
    # Each first byte that tells a length, with too few bytes behind it, just enough, and more.
    for first in (0, 0x3F, 0x40, 0x7F, 0x80, 0xBF, 0xC0, 0xDF, 0xE0, 0xEF, 0xF0, 0xF7, 0xF8, 0xFB, 0xFC, 0xFD, 0xFE, 0xFF):
        show(form, bytes([first]) + random.randbytes(9))
        for count in range(9):
            is_edge = count - behind(form, first) in (-1, 0)
            show(form, bytes([first]) + random.randbytes(count), *(("value", "rest") if is_edge else ()))
    for _ in range(60):
        show(form, random.getrandbits(random.randrange(1, 65)).to_bytes(8, "little"))
