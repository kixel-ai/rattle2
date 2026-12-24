"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

Both functions of `cases.rt` read every line: as bytes to search, and as the upper halves of floats."""

import random

random.seed(1)

CODE = b"\0\0\1"

# A start code at each place of a buffer that ends right after it, or a little later, in bytes that almost make one.
for at in (*range(0, 40), 62, 63, 64, 65, 66, 95, 96, 97, 98):
    noise = bytes(random.choice([0, 0, 1, 2, 255]) for _ in range(at)).replace(CODE, b"\0\2\1")
    print((noise + CODE + bytes(random.choice([0, 1, 3]) for _ in range(random.choice([0, 1, 40])))).hex())
# No start code, for the lengths around a block's end.
for length in (0, 1, 2, 3, 31, 32, 33, 34, 35, 65, 66, 67, 100):
    print((b"\0" * length).hex())
    print((b"\1" * length).hex())
    print((b"\0\1" * length)[:length].hex())
# Floats: zeros, subnormals, infinities, NaN, the whole range of both signs, and peaks from 0 to 1 with levels from -180 to 60.
special = [0x0000, 0x8000, 0x0001, 0x8001, 0x7F80, 0xFF80, 0x7FC0, 0xFFC0, 0x7F7F, 0xFF7F, 0x3F80, 0xBF80, 0x0080, 0x8080]
print(b"".join(it.to_bytes(2) for it in special).hex())
for count in range(1, 18):
    print(random.randbytes(2 * count).hex())
for _ in range(20):
    print(b"".join(random.choice([random.randrange(0x3000, 0x3F81), random.randrange(0xC000, 0xC335), random.randrange(0x3F80, 0x4271)]).to_bytes(2) for _ in range(random.randrange(8, 33))).hex())
