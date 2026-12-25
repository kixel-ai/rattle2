"""Prints the inputs in `moq.txt`, which `just record kuic_connection` wrote with kuic's own answers, each as hexadecimal."""

import pathlib

for line in pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines():
    print(line.split(" ")[0])
