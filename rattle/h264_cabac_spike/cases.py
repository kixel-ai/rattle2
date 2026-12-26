"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal: how many steps, the
steps, 16 contexts, and the data."""

import random

random.seed(1)

print("")
print("05")
for index in range(150):
    count = random.randrange(1, 60)
    # Some terminate or skip more often than others.
    kinds = random.choice([[0, 1, 2, 3, 4], [0, 1, 2, 5], [5, 6], [0, 5, 6, 7], list(range(8))])
    steps = [random.choice(kinds) | random.randrange(32) << 3 for _ in range(count)]
    contexts = [random.randrange(256) for _ in range(16)]
    size = random.choice([0, 1, 2, 7, 8, 9, 20, 60, 120])
    data = random.choice([random.randbytes(size), bytes(size), b"\xfd" * size])
    print(bytes([count, *steps, *contexts, *data]).hex())
# Seven bypass bins and an end at bit 16, so that the next engine starts at byte 2 and skips none.
print(bytes([8, *[5] * 7, 7, *bytes(16), 0x01, 0xFC, 0x00, 0x80, 0x00, 0x00]).hex())
