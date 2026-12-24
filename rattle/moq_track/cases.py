"""Prints inputs, each as hexadecimal: every other one in `moq.txt`, which `just record moq_track` wrote with the answers of
moq-net's cache, and random ones for `engine_cases`. The interpreter runs both functions on all of them."""

import pathlib
import random

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
cases = [line.split()[1] for line in lines[::2]]
random.seed(4)
for size in range(120):
    cases.append(random.randbytes(2 + size).hex())
print(*dict.fromkeys(cases), sep="\n")
