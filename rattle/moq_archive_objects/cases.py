"""Prints the inputs in `moq.txt`, each as hexadecimal, which `just archive-record` wrote with the answers of moq's own
`moq-archive`."""

import pathlib

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
print(*dict.fromkeys(line.split()[1] for line in lines), sep="\n")
