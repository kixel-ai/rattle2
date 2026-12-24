"""Prints inputs, each as hexadecimal: every other one in `moq.txt`, which `just record moq_model` wrote with moq-net's answers,
and frames for `flate_cases`. The interpreter runs every function on all of them, a second for
each. The last in `moq.txt` takes it too many steps."""

import pathlib
import random

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
cases = [line.split()[1] for line in lines[:-1:2]]
random.seed(4)
for size in range(3):
    for steps in (1, 7, 39, 40, 63, 64, 128):
        # One that is as long as it says, one byte less, one more, and one without the end of a flush.
        for length in (size * 40, max(size * 40 - 1, 0), size * 40 + 1):
            frame = bytes([size, steps]) + random.randbytes(length)
            cases.append((frame + bytes([0, 0, 255, 255])).hex())
        cases.append((frame + bytes([0, 0, 255])).hex())
print(*dict.fromkeys(cases), sep="\n")
