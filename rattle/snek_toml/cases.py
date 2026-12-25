"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is a text to read: what a `snek.toml` may have, made up, with some of it out of place, broken or cut off."""

import random

random.seed(1)

NAMES = ["deps", "rs", "a-b", "_1", '"moq.net"', '""', '"a b"', "7"]
TEXTS = ['""', '"a"', '"crate::f"', '"é ¬ #"', '"a\tb"', '"[x]"']
ODD = ["'a'", '"""a"""', '"\\n"', "{}", "{ a = 1 }", "1.5", "+1", "0x10", "1_000", "007", "-1", "nan", "\r", "\x00", "?", '"', "]", "[", ",", "=", "."]


def some(chance):
    return random.random() < chance


def gap():
    return random.choice(["", "", " ", " ", "\t", "  "])


def lines():
    """What may be between the items of a list."""
    return random.choice(["", "", " ", "\n  ", "\n# a, b ] \n", "\n\n"])


def items(one):
    count = random.choice([0, 1, 1, 2, 3])
    end = random.choice(["", ","]) if count else ""
    return "[" + ",".join(lines() + one() + lines() for _ in range(count)) + end + lines() + "]"


def value():
    text = lambda: random.choice(TEXTS)
    return random.choice(
        [
            text,
            lambda: random.choice(["0", "1", "1048576", "9223372036854775807", "9223372036854775808", "true", "false"]),
            lambda: items(text),
            lambda: items(lambda: items(text)),
            lambda: random.choice(ODD) if some(0.3) else text(),
        ]
    )()


def path():
    return (gap() + "." + gap()).join(random.choice(NAMES) for _ in range(random.choice([1, 1, 2, 3])))


def line():
    return random.choice(
        [
            lambda: gap() + random.choice(NAMES) + gap() + "=" + gap() + value(),
            lambda: gap() + random.choice(NAMES) + gap() + "=" + gap() + value(),
            lambda: "[" + gap() + path() + gap() + "]",
            lambda: "[[" + gap() + path() + gap() + "]]",
            lambda: "",
        ]
    )() + gap() + random.choice(["", "", "", "# é, no [table]"])


def case():
    text = "\n".join(line() for _ in range(random.choice([0, 1, 2, 4, 6])))
    if some(0.3) and text:
        at = random.randrange(len(text))
        text = random.choice([text[:at], text[:at] + random.choice(ODD) + text[at:], text[:at] + text[at + 1 :]])
    return (text + "\n" * some(0.7)).encode()


print()
for _ in range(150):
    print(case().hex())
# What isn't UTF-8.
print(b"# \xff\n".hex())
print(b'a = "\xc3"\n'.hex())
