"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal."""

import random

SEED = 1
random.seed(SEED)

# The shortest that notice a mistake in a hand-over, as (what, for whom) for each byte. Random ones rarely do.
HAND_OVERS = [
    # Whoever takes a track over has to go on from the right group.
    "14/0 7/12 8/12 2/6 14/4 7/1 9/10",
    "14/1 6/7 8/7 0/13 14/5 6/14 8/5",
    # News of an older hand-over comes late.
    "5/7 14/1 14/0 14/11 14/15 3/13 14/5 14/4 14/14 5/6 14/3",
    "4/3 14/13 1/11 2/3 14/1 14/12 7/10 14/5",
    # A worker subscribes that has yet to hear of the hand-over.
    "4/2 14/12 3/14 2/14 0/10 14/0 14/14 14/4 14/11 14/2 14/13 14/8",
    "4/15 14/15 3/13 2/3 14/1 14/10 14/5 6/2 9/11 14/3",
]

edges = [b"", b"\0", b"\xff", b"\x7f\x80", bytes(range(256)), bytes(range(255)) * 2]
edges += [bytes([byte]) * 5 for byte in (1, 2, 3, 4, 9, 10, 32, 254)]
for case in HAND_OVERS:
    pairs = [it.split("/") for it in case.split()]
    print("worker_cases", bytes(int(what) + 16 * int(whom) for what, whom in pairs).hex(), "keep")
lengths = [random.randrange(1, 80) for _ in range(180)] + [random.randrange(80, 600) for _ in range(6)]
for case in edges + [random.randbytes(length) for length in lengths]:
    print(case.hex())
