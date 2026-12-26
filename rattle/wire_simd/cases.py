"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

Both functions of `cases.rt` read every line: as the room for values and varints, and as a key and what it masks."""

import random

random.seed(1)


def varint(size):
    """Any varint of this many bytes, also one that would fit fewer."""
    tag = {1: 0, 2: 1, 4: 2, 8: 3}[size] << (8 * size - 2)
    return (tag | random.choice([0, 1, 63, random.getrandbits(8 * size - 2)]) % 2 ** (8 * size - 2)).to_bytes(size)


def show(room, *parts, is_kept=False):
    line = (bytes([room]) + b"".join(parts)).hex()
    print(line)
    if is_kept:
        print("varints_cases", line, "keep")


# One of each size at each place of a run that is otherwise short, and what is left of it if its last bytes are missing.
for size in (2, 4, 8):
    for at in range(9):
        run = [varint(1) for _ in range(16)]
        run[at] = varint(size)
        show(63, *run, is_kept=at in (0, 7, 8))
        show(63, *run[:at], run[at][:-1], is_kept=at in (0, 7, 8))
# Room that ends before the bytes do, after them, and at both ends of a run of 8.
for count in (0, 1, 7, 8, 9, 15, 16, 17, 24, 40, 63):
    for room in {0, 7, 8, 9, max(count - 1, 0), count, min(count + 1, 63), 63}:
        show(room, *(varint(1) for _ in range(count)))
# Mostly short, about even, and mostly long.
for short in (0.95, 0.5, 0.05):
    for _ in range(12):
        show(random.randrange(64), *(varint(1 if random.random() < short else random.choice([2, 4, 8])) for _ in range(random.randrange(48))))
# Eight long ones, which take the 64 bytes that eight may, a byte less and a byte more.
long = [varint(8) for _ in range(8)]
for run in (b"".join(long)[:-1], b"".join(long), b"".join(long) + varint(1), b"".join(long + [varint(4)] * 9)):
    for room in (7, 8, 9, 63):
        show(room, run, is_kept=True)
# As a mask: what a loop of 32 leaves, for every length of it. Any bytes are also varints.
for length in range(70):
    line = random.randbytes(4 + length).hex()
    print(line)
    # On either side of a register's end.
    if length % 32 in (0, 1, 15, 16, 17, 31):
        print("mask_cases", line, "keep")
print(random.randbytes(4 + 160).hex())
print()
