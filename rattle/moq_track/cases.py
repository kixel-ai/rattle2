"""Prints inputs, each as hexadecimal: every fourth one in `moq.txt`, which `just record moq_track` wrote with the answers of
moq-net's cache and track, its last three, which are rare, and random ones for `engine_cases`. The interpreter runs each
function on all of them."""

import pathlib
import random

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
cases = [line.split()[1] for line in lines[:-3:4] + lines[-3:]]
random.seed(4)
for size in range(120):
    cases.append(random.randbytes(2 + size).hex())
# Nobody woke a reader that waited past groups that were too late once one of them was evicted.
cases += [
    "010020002a002000201400000c030d01230027000c03286c00000b000d010000",
    "7424100000000014082013f80700000003321014001400000eb7030003000c041000000008a40d010300",
    # The newest group was dropped, and comes again after its track ended.
    "e0c4f3c7ff62c6d5fd0738e8",
]
print(*dict.fromkeys(cases), sep="\n")
