"""Prints a third of the inputs in `moq.txt`, which `just record moq_route` wrote, each as hexadecimal. The interpreter runs each
function on each, and takes minutes for all of them. `generated/moq_route/tests/moq.rs` compares all."""

import pathlib

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
print(*dict.fromkeys(line.split()[1] for line in lines[::3]), sep="\n")
