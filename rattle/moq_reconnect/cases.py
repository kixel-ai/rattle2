"""Prints scripts, each as hexadecimal: those in `moq.txt`, which `just record moq_reconnect` wrote with moq-net's answers, and random ones."""

import pathlib
import random


def script():
    """Six bytes of options, and steps that lead somewhere."""
    options = [random.choice([0, 0, random.randrange(256)]) for _ in range(6)]
    steps = []
    for _ in range(random.randrange(1, 40)):
        # Mostly ask, wait and answer, as a caller would.
        step = random.choice([0, 0, 0, 3, 4, 4, 4, 5, 6, 7, 7, 7, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 14, 14, 15])
        steps += [step + 16 * random.randrange(16), random.randrange(256)]
    return bytes(options + steps)


random.seed(1)
recorded = pathlib.Path(__file__).with_name("moq.txt")
cases = [line.split()[0] for line in recorded.read_text().splitlines()] if recorded.exists() else []
cases += ["00", "000000ff00000000", "000000fe00000000"]
cases += [script().hex() for _ in range(1200)]
print(*dict.fromkeys(cases), sep="\n")
