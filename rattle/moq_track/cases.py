"""Prints inputs, each as hexadecimal: random ones for `engine_cases`, and some that once found a fault."""

import random

cases = []
random.seed(4)
for size in range(120):
    cases.append(random.randbytes(2 + size).hex())
# Nobody woke a reader that waited past groups that were too late once one of them was evicted.
cases += [
    "010020002a002000201400000c030d01230027000c03286c00000b000d010000 keep",
    "7424100000000014082013f80700000003321014001400000eb7030003000c041000000008a40d010300 keep",
    # The newest group was dropped, and comes again after its track ended.
    "e0c4f3c7ff62c6d5fd0738e8 keep",
]
print(*dict.fromkeys(cases), sep="\n")
