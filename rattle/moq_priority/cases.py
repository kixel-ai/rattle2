"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal."""

import random

SEED = 1
random.seed(SEED)

# Operations are three bytes each, so a random byte says what to do and the next two to whom.
cases = [b"", b"\0", bytes([3, 7, 9] * 7 + [4, 5, 0] * 6)]
cases += [random.randbytes(3 * random.randrange(1, 60)) for _ in range(80)]
# Enough streams to pass the queue's 255 places, which then empties again.
for _ in range(4):
    steps = [[random.choice([0, 1, 2, 3, 3, 3]), random.randrange(256), random.randrange(256)] for _ in range(14)]
    steps += [[random.choice([4, 5, 6, 7]), random.randrange(256), random.randrange(256)] for _ in range(90)]
    cases.append(bytes(sum(steps, [])))
for case in cases:
    print(case.hex())
