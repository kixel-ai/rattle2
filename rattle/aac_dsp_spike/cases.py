"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

The lowest bit of the first byte says whether the numbers are any floats at all, with NaNs among them. Each byte is also a frame:
two bits for the sequence of windows, and one each for the shapes of the windows before and now.
"""

import random

random.seed(1)


def frame(sequence, before, shape, any=0):
    return any | sequence << 1 | before << 3 | shape << 4


# Each sequence of windows with each pair of shapes, and then each that a stream may have, in a row. Those that change the shape
# are kept, as they reach both windows of each length.
for any in (0, 1):
    for sequence in range(4):
        for shapes in range(4):
            keep = " keep" if any == 0 and shapes in (1, 2) else ""
            print(bytes([frame(sequence, shapes & 1, shapes >> 1, any)]).hex() + keep)
print(bytes([frame(0, 0, 0), frame(1, 0, 1), frame(2, 1, 1), frame(3, 1, 0), frame(0, 0, 1)]).hex() + " keep")
for _ in range(6):
    print(random.randbytes(random.randrange(1, 4)).hex())
