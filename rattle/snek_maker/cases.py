"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is what every plan uses, a few `snek.toml`, and crates with a mode each, as `src/replay.rt` reads them. All is made up, and some
crates can't be planned."""

import random

random.seed(1)

COMMIT = "0123456789abcdef0123456789abcdef01234567"
DIGEST = "0123456789abcdef" * 4
ROOT = f"""targets = ["host"]
repository = "a/b"
[rattle]
commit = "{COMMIT}"
compiler = "{DIGEST}"
[rattle.stdlib]
release = "stdlib-1"
sha256 = "{DIGEST}"
[upstream.moq]
url = "https://github.com/moq-dev/moq"
[upstream.moq.pins]
main = "{COMMIT}"
"""
PATHS = ["src/a.rt", "src/a/b.rt", "src/a-b.rt", "specs/S.antt", "lemmas/L.antt", "proofs/Impls.antt", "proofs/Lib.antt", "README.md"]


def number(it):
    return it.to_bytes(2, "little")


def text(it):
    return number(len(it)) + it.encode()


def texts(them):
    return number(len(them)) + b"".join(map(text, them))


def some(chance):
    return random.random() < chance


def flag(it):
    return bytes([it])


def files(paths, of_program=0.0):
    paths = random.sample(paths, len(paths))
    return number(len(paths)) + b"".join(text(it) + random.randbytes(32) + flag(some(of_program)) for it in paths)


def maybe(it):
    return b"\0" if it is None else b"\1" + it


def mode():
    of = random.choice([0, 0, 0, 1, 2, 3, 3, 4, 5, 6, 7, 8, 9, 10, 11, 11])
    more = {
        5: lambda: text("m::f"),
        6: lambda: random.randbytes(32),
        8: lambda: text("link.sh") + files(["link.sh", "a.c"]) + text("list.txt") + maybe(random.choice([None, bytes(32)])) + number(256),
        9: lambda: random.randbytes(32),
        10: lambda: random.randbytes(32) + texts(["a"]),
        11: lambda: texts(random.choice([[], ["f", "g"]])),
    }
    return flag(of) + more.get(of, bytes)()


def wanted():
    calls = random.choice([None, "m::calls"])
    lists = [random.choice([[], ["m::s"]]), ["m::f", "m::g"], random.choice([[], ["m::f"], ["m::x::h", "calls"]])]
    return b"".join(map(texts, lists)) + maybe(None if calls is None else text(calls)) + random.randbytes(32)


def crates(names):
    chosen = [it for it in names if some(0.8)] or names[:1]
    out = number(len(chosen))
    for at, name in enumerate(chosen):
        roots = ["src/main.rt"] if at + 1 == len(chosen) and some(0.5) else []
        roots += ["src/lib.rt"] if not roots or some(0.5) else []
        roots = roots if some(0.97) else []
        out += text("rattle/" + name) + files(roots + [it for it in PATHS if some(0.6)], 0.1) + flag(some(0.2))
    names = [it.split("/")[-1] for it in chosen]
    own = b"\1" + b"".join(texts(names[:at]) for at in range(len(names))) if some(0.1) else b"\0"
    return out + own


def tools():
    harness = ["src/main.rt", "src/protocol.rt", "run_tests.sh"]
    printing = ["/ours/print.sh", "/ours/interpret.sh", "/ours/steps.py", "/ours/mirtext/src/main.rt", "/ours/interpret/src/main.rt"]
    return b"".join(map(files, [harness, printing, ["/ours/steps.py", "/ours/corpus/join/src/main.rt"], ["/ours/lines/make.py"]]))


def case():
    names = random.choice([["a"], ["a", "b"], ["a", "x/b", "c"], ["a", "x/a"], ["a", "std"]])
    entries = []
    for at, name in enumerate(names):
        deps = ", ".join(f'"{it}"' for it in names[:at] if some(0.7))
        lines = [f"deps = [{deps}]"]
        if some(0.3):
            lines += ["[c.exports]", 'g = "m::g"', 'f = "m::f"']
        elif some(0.4):
            lines += ["[rs]", 'exports = ["m::g", "m::f"]', 'calls = "m::calls"']
        entries.append(text(name) + text("\n".join(lines) + "\n"))
    out = texts(["Base"]) + texts(["Base", "Linux"]) + tools() + text(ROOT) + number(len(entries)) + b"".join(entries)
    for at in range(len(names)):
        out += b"\1" + number(at)
    for _ in range(random.choice([1, 1, 2])):
        out += b"\0" + crates(names) + mode() + maybe(random.choice([None, wanted()]))
    return out


print()
for _ in range(24):
    whole = case()
    # Some end too early.
    print((whole[: random.randrange(len(whole))] if some(0.05) else whole).hex())
