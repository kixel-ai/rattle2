"""Prints the inputs in `moq.txt`, which `just mux-record` wrote with moq-mux's answers, each as hexadecimal. The interpreter would
need too long for those with `-long`."""

import pathlib

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
print(*dict.fromkeys(line.split()[1] for line in lines if line.startswith("jitter ")), sep="\n")
