"""Prints the inputs, each as hexadecimal: those in `moq.txt`, which `just record moq_archive_objects` wrote with the answers of moq's own
`moq-archive`, and scripts for `moq_archive`'s loader and cuts, which moq doesn't have to compare with."""

import pathlib
import random

lines = pathlib.Path(__file__).with_name("moq.txt").read_text().splitlines()
print(*dict.fromkeys(line.split()[1] for line in lines), sep="\n")
rng = random.Random(5)
for _ in range(400):
    print(rng.randbytes(1 + 3 * rng.randrange(40)).hex())
