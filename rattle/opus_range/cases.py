"""Prints the inputs of `kodecs.txt`, which the interpreter and the translation both run, each as a line of hexadecimal."""

from pathlib import Path

lines = Path(__file__).with_name("kodecs.txt").read_text().splitlines()
print("\n".join(dict.fromkeys(line.split(" ")[1] for line in lines)))
