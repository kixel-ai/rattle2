"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

Each byte is pushed to a store, whose values have a variant or an option for each remainder of it."""

import random

random.seed(1)

print()
# Entries of one byte, which have each kind of value but no list.
for start in range(0, 256, 4):
    print(bytes([start]).hex())
for length in (2, 3, 5, 9, 17, 40):
    for _ in range(6):
        print(random.randbytes(length).hex())
# One entry with a long list, whose blocks grow a few times.
print("views_cases", bytes([8] + [9] * 5 + list(range(1, 100, 2))).hex(), "keep")
