"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is a plan and what a schedule of it is asked and told, as `src/replay.rt` reads it. It is told of steps in any order, and in some
lines also of those that it didn't ask about."""

import random

random.seed(1)

REUSE, AFRESH, ONLY_LOOK = 0, 1, 2


def number(it):
    return it.to_bytes(2, "little")


def text(it):
    return number(len(it)) + it.encode()


def texts(them):
    return number(len(them)) + b"".join(map(text, them))


def some(chance):
    return random.random() < chance


def files(paths):
    return number(len(paths)) + b"".join(text(it) + random.randbytes(32) for it in paths)


def plan(count):
    """The steps, and what each writes."""
    wrote = [[f"/{id}{part}" for part in "ab"[: random.choice([1, 1, 2])]] for id in range(count)]
    steps = b""
    for id in range(count):
        # Sometimes a step reads from itself, or what its producer doesn't write.
        inputs = {f"/ours/{id}": b"\0" + random.randbytes(32)} if some(0.5) else {}
        for source in range(id):
            if some(0.4):
                inputs[random.choice(wrote[source])] = b"\1" + number(source)
        if some(0.02):
            inputs["/late"] = b"\1" + number(id)
        if id and some(0.03):
            inputs["/unwritten"] = b"\1" + number(0)
        read = b"".join(text(path) + it for path, it in inputs.items())
        steps += number(0) + texts(["/stdlib/rattle"]) + number(len(inputs)) + read + texts(wrote[id]) + bytes(3)
    return random.randbytes(32) + text("s") + text("c") + random.randbytes(32) + number(count) + steps, wrote


def case():
    count = random.choice([1, 2, 3, 4, 5])
    bytes_, wrote = plan(count)
    kinds = b"".join(number(random.randrange(3)) + number(random.choice([0, 1, 1, 2, 3, 7])) + bytes([some(0.85)]) for _ in range(count))
    policy = random.choice([REUSE, REUSE, AFRESH, ONLY_LOOK])
    events = b""
    for _ in range(random.choice([2, 2 * count, 3 * count])):
        # It mostly asks, and then tells something of each step, as only the schedule knows whose turn it is.
        events += b"\0" * random.randrange(3)
        for id in random.sample(range(count + 1), count + 1):
            paths = wrote[id] if id < count else ["/x"]
            paths = paths[1:] if some(0.05) else paths
            if some(0.3):
                events += b"\1" + number(id) + files(paths) if some(0.4) else b"\2" + number(id)
            if some(0.3):
                events += b"\3" + number(id) + files(paths) if some(0.8) else bytes([random.choice([4, 5])]) + number(id)
    budget = 0 if some(0.03) else random.choice([1, 2, 5])
    return bytes_ + kinds + bytes([policy]) + number(budget) + events + b"\0\6"


print()
for _ in range(50):
    whole = case()
    # Some end too early.
    print((whole[: random.randrange(len(whole))] if some(0.05) else whole).hex())
