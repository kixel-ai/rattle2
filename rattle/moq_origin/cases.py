"""Prints scripts, each as hexadecimal: those in `moq.txt`, which `just record moq_origin` wrote with moq-net's answers, and random ones."""

import pathlib
import random


def script():
    """Options with small limits, and steps with numbers that may mean something."""
    options = [random.randrange(2), random.randrange(12), random.randrange(4), random.randrange(4)]
    steps = [random.choice([random.randrange(16), random.randrange(5)]) for _ in range(random.randrange(4, 160))]
    return bytes(options + steps)


random.seed(1)
recorded = pathlib.Path(__file__).with_name("moq.txt")
cases = [line.split()[0] for line in recorded.read_text().splitlines()] if recorded.exists() else []
cases += ["00", "01040000000102000002010700"]
cases += [script().hex() for _ in range(1200)]
print(*dict.fromkeys(cases), sep="\n")
