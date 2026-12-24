"""Prints the inputs in `moq.txt`, which `just record moq_mux_fmp4` wrote with the real crates' answers, each as hexadecimal."""

import pathlib

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
print(*dict.fromkeys(line.split()[1] for line in lines), sep="\n")
