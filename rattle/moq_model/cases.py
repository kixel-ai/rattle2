"""Prints inputs, each as hexadecimal: every other one in `moq.txt`, which `just record moq_model` wrote with moq-net's answers.
The interpreter runs every function on all of them, a second for each. The last in `moq.txt` takes it too many steps."""

import pathlib

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
cases = [line.split()[1] for line in lines[:-1:2]]
print(*dict.fromkeys(cases), sep="\n")
