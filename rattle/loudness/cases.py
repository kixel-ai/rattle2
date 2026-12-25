"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal: the upper halves of floats."""

import random

random.seed(1)

print()
# Floats: zeros, subnormals, infinities, NaN, the whole range of both signs, and peaks from 0 to 1 with levels from -180 to 60.
special = [0x0000, 0x8000, 0x0001, 0x8001, 0x7F80, 0xFF80, 0x7FC0, 0xFFC0, 0x7F7F, 0xFF7F, 0x3F80, 0xBF80, 0x0080, 0x8080]
print(b"".join(it.to_bytes(2) for it in special).hex(), "keep")
for count in range(1, 18):
    print(random.randbytes(2 * count).hex())
for _ in range(20):
    print(b"".join(random.choice([random.randrange(0x3000, 0x3F81), random.randrange(0xC000, 0xC335), random.randrange(0x3F80, 0x4271)]).to_bytes(2) for _ in range(random.randrange(8, 33))).hex())
