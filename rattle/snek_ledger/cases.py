"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is a plan and what came of its steps, as `src/replay.rt` reads it. Most plans are small proofs in which one thing may be
wrong, so that one claim in three or so is `proven`."""

import random

random.seed(1)

RATTLE = "stdlib/rattle"
SPOILS = ["--trial", "--no-callees", "--only", "--unproved", "--tria", "--trial=1", "-O2", "-", "--axiom", "--image", "--foreign-stack"]


def number(it):
    return it.to_bytes(2, "little")


def text(it):
    return number(len(it)) + it.encode()


def texts(them):
    return number(len(them)) + b"".join(map(text, them))


def digest():
    return random.randbytes(32)


def some(chance):
    return random.random() < chance


def files(paths):
    return number(len(paths)) + b"".join(text(it) + digest() for it in paths)


class Step:
    def __init__(self, about, words, inputs, outputs):
        self.about, self.words, self.inputs, self.outputs = about, words, inputs, outputs
        self.has_checkout, self.is_kept, self.is_foreign = some(0.1), False, False

    def bytes(self):
        inputs = [text(path) + (bytes([0]) + digest() if step is None else bytes([1]) + number(step)) for path, step in self.inputs]
        flags = bytes([self.has_checkout, self.is_kept, self.is_foreign])
        return number(self.about) + texts(self.words) + number(len(inputs)) + b"".join(inputs) + texts(self.outputs) + flags


def proof(crates):
    """The steps of a program and the libraries below it, without what the real ones have more of."""
    steps, bodies, typings = [], [], []

    def add(about, step, inputs, outputs, words=()):
        command = [RATTLE, step, "--output", outputs[0], "--crate-name", f"c{about}", *words, *(path for path, _ in inputs)]
        steps.append(Step(about, command, inputs, outputs))
        return len(steps) - 1

    for it in range(crates):
        source = [(f"crates/c{it}/src/lib.rt", None)]
        bodies.append(add(it, "bodies", source, [f"proofs/c{it}.rtb", f"proofs/c{it}.rtg"]))
        theorem = add(it, "theorem", source + [(f"crates/c{it}/proofs/Lib.antt", None)], [f"proofs/c{it}.theorem"], ["--threads", "12"])
        if it + 1 < crates:
            typings.append(add(it, "typing", [(f"proofs/c{it}.theorem", theorem)], [f"proofs/c{it}.typing"]))
    last = crates - 1
    inputs = [(f"proofs/c{it}.rtb", step) for it, step in enumerate(bodies)]
    inputs += [(f"proofs/c{it}.typing", step) for it, step in enumerate(typings)] + [(f"proofs/c{last}.theorem", theorem)]
    verdict = add(last, "verdict", inputs, [f"proofs/c{last}.mir", f"proofs/c{last}.axioms"], ["--mir"])
    return steps, verdict


def spoil(steps, needs):
    """One thing that a proof can't have, or that changes nothing."""
    step = random.choice(steps)
    kind = random.randrange(9)
    if kind == 0:
        step.words.insert(random.randrange(2, len(step.words) + 1), random.choice(SPOILS))
    elif kind == 1:
        step.words[random.randrange(2)] = random.choice(["link", "bash", "", "stdlib/rattl", "build", "typing"])
    elif kind == 2:
        step.is_kept = True
    elif kind == 3:
        step.is_foreign, step.words = True, random.choice([["image.sh"], ["bash", step.words[1]]])
    elif kind == 4 and len(needs) > 1:
        needs.remove(random.choice(needs))
    elif kind == 5:
        needs.append(random.choice([0, len(steps), 999]))
    elif kind == 6:
        step.about = random.randrange(3)
    elif kind == 7:
        step.words = step.words[: random.randrange(3)]
    else:
        random.shuffle(needs)


def place(step, path):
    return number(step) + text(path)


def claims(steps, verdict):
    path = random.choice(steps[verdict].outputs + ["/nothing"]) if some(0.3) else steps[verdict].outputs[0]
    at = place(verdict if some(0.9) else random.randrange(len(steps) + 1), path)
    return [b"\0", b"\1" + at, b"\2", b"\3" + at, b"\4" + at, b"\5", b"\6", b"\7" + at]


def case():
    steps, verdict = proof(random.randrange(1, 3))
    needs = list(range(len(steps)))
    if some(0.7):
        spoil(steps, needs)
    plan = digest() + text("sha256-" * some(0.9)) + text("commit") + digest() + digest() + digest() + number(len(steps)) + b"".join(it.bytes() for it in steps)
    events = b""
    goes_wrong = random.randrange(3 * len(steps))
    for id, step in enumerate(steps):
        if some(0.3):
            events += b"\0" + number(id)
        paths = list(step.outputs)
        if id == goes_wrong:
            kind = random.randrange(6)
            if kind == 0:
                paths.pop()
            elif kind == 1:
                paths[0] = "/other"
            elif kind == 2:
                paths.append(paths[0])
            else:
                events += bytes([kind + 1 if kind < 4 else kind - 1]) + number(id)
        random.shuffle(paths)
        events += bytes([random.choice([1, 2])]) + number(id) + files(paths)
        # Again, which says nothing new.
        if some(0.1):
            events += bytes([random.randrange(1, 3)]) + number(random.randrange(len(steps) + 1)) + files(paths)
    chosen = claims(steps, verdict)
    for claim in chosen[:4] + random.sample(chosen[4:], 1):
        events += b"\5" + claim + number(len(needs)) + b"".join(map(number, needs))
    return plan + events


print()
for _ in range(120):
    whole = case()
    # Some end too early.
    print((whole[: random.randrange(len(whole))] if some(0.05) else whole).hex())
