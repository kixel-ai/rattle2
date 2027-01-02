"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal."""

import random

random.seed(1)

# Around the end of each tile, with bytes that all differ within one.
for length in (0, 1, 8, 63, 64, 65, 127, 128, 129, 191, 192, 193, 200):
    start = random.randrange(256)
    line = bytes((start + i) % 256 for i in range(length)).hex()
    print(line)
    if length in (63, 64, 129):
        print("turn_cases", line, "keep")
# A single byte that isn't 0, at each corner and some places between, shows where that place goes.
for at in (0, 1, 7, 8, 27, 36, 55, 56, 62, 63):
    print(bytes(255 * (i == at) for i in range(64)).hex())
for _ in range(20):
    print(random.randbytes(random.randrange(201)).hex())
