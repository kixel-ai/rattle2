"""Prints scripts, each as hexadecimal: those in `moq.txt`, which `just record moq_origin` wrote with moq-net's answers, and random ones."""

import pathlib
import random


def origin():
    """Steps of an origin in no order that makes sense, which the recorded ones have. The first byte says that it is one."""
    return bytes([128 + random.randrange(2)] + [random.choice([random.randrange(15), random.randrange(256)]) for _ in range(random.randrange(4, 240))])


def script():
    """Options with small limits, and steps with numbers that may mean something."""
    options = [random.randrange(2), random.randrange(12), random.randrange(4), random.randrange(4)]
    steps = [random.choice([random.randrange(16), random.randrange(5)]) for _ in range(random.randrange(4, 160))]
    return bytes(options + steps)


def resume():
    """Steps of a track's resume in no order that makes sense, which the recorded ones have. The first byte says that it is one."""
    return bytes([64] + [random.choice([random.randrange(3) * 16 + random.randrange(16), random.randrange(256)]) for _ in range(random.randrange(4, 160))])


random.seed(1)
recorded = pathlib.Path(__file__).with_name("moq.txt")
cases = [line.split()[0] for line in recorded.read_text().splitlines()] if recorded.exists() else []
cases += ["00", "01040000000102000002010700"]
cases += [script().hex() for _ in range(1200)]
cases += ["80", "81"] + [origin().hex() for _ in range(300)]
cases += ["40"] + [resume().hex() for _ in range(300)]
print(*dict.fromkeys(cases), sep="\n")
