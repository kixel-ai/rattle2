"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is a `Block`, how far it moves across and down, 1 to average, and then samples: a third for the destination, and the
rest for the source."""

import random

random.seed(1)


def samples(kind, count):
    """Any, only the least and the most, or stripes, for which the filters overshoot."""
    if kind == 0:
        return random.randbytes(count)
    if kind == 1:
        return bytes(random.choice([0, 255]) for _ in range(count))
    period, phase = random.randrange(1, 7), random.randrange(7)
    return bytes(255 * ((it + phase) // period % 2) for it in range(count))


def show(block, across, down, average, more, kind=0, spare=0):
    dst_stride, src_stride, at, width, height = block
    dst = (max(height, 1) - 1) * dst_stride + width
    src = at + (max(height, 1) + more - 1) * src_stride + width + more
    # The halves have to come out as the reader cuts them.
    if src < 2 * dst:
        src = 2 * dst
    dst = src // 2
    src, dst = src + spare, dst + (spare < 0 and 0)
    total = src + dst
    while total // 3 < dst:
        total += 1
    bytes_ = samples(random.randrange(3), total // 3) + samples(kind, total - total // 3)
    print((bytes([*block, across, down, average]) + bytes_).hex())


def exact(block, across, down, average, more, which):
    """Slices that end just at their last sample, or one before it, for the source or the destination."""
    dst_stride, src_stride, at, width, height = block
    dst = (height - 1) * dst_stride + width
    src = at + (height + more - 1) * src_stride + width + more
    third = dst if which == "dst" else (src + 1) // 2
    if which == "src":
        # A third is the destination, so the source is twice that, or one more or two.
        for total in range(3 * src // 2 - 3, 3 * src // 2 + 3):
            print((bytes([*block, across, down, average]) + samples(0, total)).hex())
    else:
        for total in range(3 * third - 2, 3 * third + 2):
            print((bytes([*block, across, down, average]) + samples(0, total)).hex())


# Each fraction of luma, in each size, put and averaged, over each kind of samples.
for down in range(4):
    for across in range(4):
        for width in (4, 8, 16):
            height = random.choice([4, 8, 16]) if width > 4 else 4
            block = (width + random.randrange(3), width + 6 + random.randrange(4), random.randrange(3), width, height)
            show(block, across, down, random.randrange(2), 6, random.randrange(3))
# The largest sums of the center's two passes, of both signs.
SIGNS = [1, -1, 1, 1, -1, 1]
for flip in (0, 1):
    block = (4, 10, 0, 4, 4)
    src = [255 * ((SIGNS[y % 6] * SIGNS[x % 6] > 0) ^ flip) for y in range(10) for x in range(10)]
    print((bytes([*block, 2, 2, 0]) + samples(0, len(src) // 2) + bytes(src)).hex())
# Chroma, whose fractions go up to 7.
for down in range(8):
    for across in range(8):
        width = random.choice([2, 4, 8])
        block = (width + random.randrange(3), width + 1 + random.randrange(4), random.randrange(3), width, random.choice([2, 4, 8]))
        show(block, across, down, random.randrange(2), 1, random.randrange(3))
# Wrong fractions, sizes and strides.
for block, across, down in [
    ((16, 24, 0, 16, 4), 4, 0),
    ((16, 24, 0, 16, 4), 0, 4),
    ((16, 24, 0, 8, 4), 8, 1),
    ((16, 24, 0, 8, 4), 1, 255),
    ((16, 24, 0, 5, 4), 1, 1),
    ((16, 24, 0, 0, 4), 1, 1),
    ((16, 24, 0, 8, 0), 1, 1),
    ((16, 24, 0, 4, 17), 1, 1),
    ((3, 24, 0, 4, 4), 1, 1),
    ((16, 0, 0, 4, 4), 3, 3),
    ((16, 1, 5, 4, 16), 2, 2),
]:
    show(block, across, down, 0, 6)
# Both slices, just long enough and not.
exact((4, 10, 1, 4, 4), 3, 3, 0, 6, "src")
exact((16, 9, 0, 16, 4), 1, 3, 1, 6, "dst")
exact((8, 9, 1, 8, 2), 3, 3, 0, 1, "src")
exact((9, 1, 0, 8, 3), 3, 3, 1, 1, "dst")
# No samples, and fewer bytes than say what to do.
print("0808000404010100")
print("0808000404")
print()
