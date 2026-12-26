"""Prints inputs for the functions of a crate that has no others, each as a line of hexadecimal. `just record` picks from them, and
takes all with `keep`."""

import random

SEED = 1
random.seed(SEED)

edges = [b"", b"\0", b"\xff", b"\x7f\x80", bytes(range(256)), bytes(range(255)) * 2]
# These totals just pass what 8 and 16 bits hold.
edges += [b"\xff" * 2, b"\xff" * 257, b"\xff" * 258]
edges += [bytes([byte]) * 5 for byte in (1, 2, 3, 4, 9, 10, 32, 254)]
lengths = [random.randrange(1, 80) for _ in range(180)] + [random.randrange(80, 600) for _ in range(6)]
for case in edges:
    # Miri would take minutes for the long ones, so they are only there if they reach more.
    print(case.hex() + (" keep" if len(case) <= 5 else ""))
for length in lengths:
    print(random.randbytes(length).hex())
