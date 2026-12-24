"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is a text to read: what Rattle prints, made up, with some lines in the wrong place, broken or cut off."""

import random

random.seed(1)

NAMES = ["x", "y", "if-n-eq0", "args", "len-2"]
CLAIMS = ["1 < 2", "", "{ is : ¬ (n ≡ 0); }", "a : b, c", " x"]


def some(chance):
    return random.random() < chance


def name():
    return random.choice(NAMES)


def item():
    """A line, or a few that belong together, as they are among goals."""
    return random.choice(
        [
            lambda: [f"      {name()} : {random.choice(CLAIMS)}"],
            lambda: [f"      {name()} :", "      | inl way", "        z : 1", "      }"],
            lambda: ["      -- no longer known: " + ", ".join(name() for _ in range(random.choice([1, 2])))],
            lambda: [f"    goal {name()}, line {random.choice([1, 290, '+1', 2**64])} : {random.choice(CLAIMS)}"],
            lambda: [f"    goal {name()} : {random.choice(CLAIMS)}", "      -- a hint"],
            lambda: [f"    by hand {name()} : {random.choice(CLAIMS)}"],
            lambda: ["    -- the contract of f.closure:", "    given x : ℕ", "    -- the goals of f:"],
            lambda: ["    given x : ℕ"],
            lambda: ["    to answer them, write"],
            lambda: ["      odd"],
        ]
    )()


def error():
    message = random.choice(["`f` has goals that its tactic doesn't prove"] * 4 + ["no", "these invariants of its values aren't proved"])
    lines = [f"error: {message}"]
    if some(0.9):
        lines += [random.choice([" --> /a.rt:1:12"] * 6 + ["  --> /a.rt:1", "--> a:b:1:1"])]
        lines += ["  |", "1 | fn f() {}", "  | ^^"][: random.choice([3, 3, 3, 1])]
    for _ in range(random.randrange(7)):
        lines += item()
    return lines + [""] * some(0.9)


def broken(line):
    return random.choice(["what is " + line, line.lstrip(), "    " + line, line[: random.randrange(len(line) + 1)], line + "\r"])


def case():
    count = random.choice([0, 1, 1, 2, 3])
    lines = [line for _ in range(count) for line in error()]
    lines.append(f"found {count if some(0.9) else 7} error{'s' * (count != 1)}")
    if some(0.4):
        at = random.randrange(len(lines))
        lines[at] = broken(lines[at])
    return "\n".join(lines) + "\n" * some(0.9)


print()
for _ in range(80):
    print(case().encode().hex())
# As many as Rattle prints, and more.
for count, said in [(100, 100), (100, 130), (101, 101)]:
    print(("error: no\n" * count + f"found {said} errors\n").encode().hex())
