"""Prints scripts, each as hexadecimal: those in `moq.txt`, which `just record moq_relay` wrote with the real relay's answers, and random ones."""

import pathlib
import random


def script(steps, first=None):
    """Bytes whose steps, by the byte modulo 8, are drawn from `steps`."""
    out = [] if first is None else [first]
    for _ in range(random.randrange(1, 24)):
        out.append(random.choice(steps) + 8 * random.choice([0, 0, 1, 1, 2, 3, 4, 5, 18, 20, 31]))
    return bytes(out)


random.seed(1)
recorded = pathlib.Path(__file__).with_name("moq.txt")
cases = [line.split()[1] for line in recorded.read_text().splitlines()] if recorded.exists() else []
cases += ["00", "80", "05"]
for _ in range(300):
    # A drain, a relay that is replaced, one that takes over, and a link.
    cases.append(script([0, 0, 1, 2, 2, 2, 2, 3, 4, 5, 6, 7]).hex())
    cases.append(script([0, 0, 1, 1, 1, 2, 3, 4, 5, 6, 7], random.randrange(256)).hex())
    cases.append(random.randbytes(random.randrange(2, 16)).hex())
    cases.append(script([0, 0, 0, 1, 2, 2, 3, 3, 3, 4, 4, 5, 6, 7]).hex())
print(*dict.fromkeys(it for it in cases if it), sep="\n")
