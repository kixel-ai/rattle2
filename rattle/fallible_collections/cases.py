"""Prints scripts for the deque and the map, each as a line of hexadecimal: every byte is a step."""

import random

random.seed(1)

for step in range(8):
    print(bytes([step | 24]).hex())
    print(bytes([step | 24] * 9).hex())

# From none to several times grown, with little removed.
for length in (5, 17, 60, 150):
    print(bytes(random.choice((0, 1, 2)) | random.randrange(32) << 3 for _ in range(length)).hex())

for length in (3, 8, 20, 50, 120):
    for _ in range(24):
        print(random.randbytes(length).hex())
