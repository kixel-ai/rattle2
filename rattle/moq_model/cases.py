"""Prints inputs, each as hexadecimal: every other one in `moq.txt`, which `just record moq_model` wrote with moq-net's answers,
and the first three that crowd a record. The interpreter runs every function on all of them, a second for each. The last of `skips`
and the other two take it too many steps."""

import pathlib

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
last = max(at for at, line in enumerate(lines) if line.startswith("skips "))
cases = [line.split()[1] for line in lines[:last:2] + lines[last + 1 : last + 4]]
print(*dict.fromkeys(cases), sep="\n")
