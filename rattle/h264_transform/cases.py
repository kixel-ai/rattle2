"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is two strides, the QP with 128 to skip the first coefficient, and the samples of two blocks, strips or
macroblocks, half for each."""

import random

random.seed(1)


def show(strides, qp, skip_dc, src, pred, *keep):
    print((bytes([*strides, qp | skip_dc << 7]) + bytes(src) + bytes(pred)).hex(), *keep)


def block(kind):
    """16 samples: any, only the least and the most, or close to one value."""
    if kind == 0:
        return random.randbytes(16)
    if kind == 1:
        return [random.choice([0, 255]) for _ in range(16)]
    middle = random.randrange(4, 252)
    return [middle + random.randrange(-4, 4) for _ in range(16)]


# The differences that a transform makes the most of: as far apart as samples get, in the sign of each of its products.
CORE = [[1, 1, 1, 1], [2, 1, -1, -2], [1, -1, -1, 1], [1, -2, 2, -1]]
for row in CORE:
    for column in CORE:
        signs = [a * b > 0 for a in row for b in column]
        qp = random.randrange(52)
        show((4, 4), qp, False, [255 * it for it in signs], [255 * (not it) for it in signs], "keep")

# Every QP, with and without the first coefficient, and each kind of block.
for qp in range(52):
    for skip_dc in (False, True):
        show((4, 4), qp, skip_dc, block(random.randrange(3)), block(random.randrange(3)))
# No such QP.
show((4, 4), 52, False, block(0), block(0), "keep")
show((4, 4), 63, True, block(0), block(0), "keep")

# Rows further apart, or on top of each other, and slices that end just at or before their last row.
for strides in [(0, 0), (1, 3), (5, 4), (4, 5), (7, 7), (16, 16), (255, 1)]:
    for spare in (-1, 0, 1):
        length = max(3 * max(strides) + 4 + spare, 0)
        show(strides, random.randrange(52), random.random() < 0.5, random.randbytes(length), random.randbytes(length), "keep")
for length in range(6):
    show((0, 0), 20, False, random.randbytes(length), random.randbytes(length))

def wide(kinds):
    """Rows of 16 samples, four for each kind of block, which each of the four across takes in turn."""
    rows = []
    for at in range(len(kinds)):
        blocks = [block(kinds[(at + it) % len(kinds)]) for it in range(4)]
        rows += [sample for row in range(4) for it in blocks for sample in it[4 * row : 4 * row + 4]]
    return rows


# Strips, whose four blocks differ, and macroblocks.
for qp in range(0, 52, 3):
    kinds = [random.randrange(3) for _ in range(4)]
    show((16, 16), qp, qp % 2 == 1, wide(kinds[:1]), wide(kinds[1:2]))
for row in CORE:
    across = [255 * (row[y] * CORE[it][x] > 0) for y in range(4) for it in range(4) for x in range(4)]
    show((16, 16), random.randrange(52), False, across, [255 - it for it in across])
    show((16, 16), random.randrange(52), True, across * 4, [255 - it for it in across] * 4)
for qp in (0, 20, 51):
    show((16, 16), qp, False, wide([0, 1, 2, 0]), wide([2, 2, 1, 0]))

# As above, for the last row of a strip and that of a macroblock.
for last, strides in [(3, (0, 0)), (3, (16, 19)), (3, (23, 5)), (15, (16, 17)), (15, (3, 0)), (15, (18, 16))]:
    for spare in (-1, 0):
        length = last * max(strides) + 16 + spare
        show(strides, random.randrange(52), random.random() < 0.5, random.randbytes(length), random.randbytes(length), "keep")
print()
print("0404")
