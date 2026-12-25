"""Prints scripts, each as hexadecimal, for `moq_archive`'s loader and cuts, which moq doesn't have to compare with."""

import random

rng = random.Random(5)
for _ in range(400):
    print(rng.randbytes(1 + 3 * rng.randrange(40)).hex())
