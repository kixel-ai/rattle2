"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line has a few things that a run reads, as `src/replay.rt` says: crates with their sources, crates by their files' names, what Git prints
beside the paths of an image, whole manifests beside what Git prints, and texts with some `extern`. All are made up."""

import random

random.seed(1)

COMMIT = "0123456789abcdef0123456789abcdef01234567"
DIGEST = "0123456789abcdef" * 4
ROOT = f"""targets = ["host"]
repository = "kixel-ai/rattle2"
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
ENTRIES = [
    "",
    '[rs]\nexports = ["a::b", "a::a"]\ninterpreted = ["a::c"]\nshown = ["d"]\ncalls = "a::d"\n',
    '[rs]\nexports = []\ninterpreted = []\n',
    '[c]\nopaque = []\ninterpreted = ["a"]\n[c.exports]\ng = "a::g"\nf = "a::f"\n',
    '[js]\n[js.exports]\n"a::f" = "f"\n"a::e" = "e"\n',
]
NAMES = ["a", "b", "ab", "mod", "c_1"]
PATHS = ["src/lib.rt"] * 3 + ["src/main.rt"] * 3 + ["src/a.rt", "src/b.rt", "src/a/mod.rt", "src/a/b.rt", "src/ab.rt", "src/mod.rt", "src/c_1.rt", "src/.rt"]
PATHS += ["src/a.txt", "src/a", "specs/Lib.antt", "specs/a.rt", "lemmas/A.antt"]
# What a program comes from, and what it doesn't.
INSIDE = PATHS + ["cases.py", "api.json", "bugs.py", "snek.toml", "LICENSE", "imports.axioms", "imports.axioms2", "mir/a.mir", "mir", "mirs", "a.md", "x/a.c", "a.h", "proofs/Lib.antt", "srcs/a.rt"]
OURS = ["rattle/cases.py", "rattle/print.sh", "rattle/interpret.sh", "rattle/interpret", "rattle/interpreter.sh", "rattle/mirtext/a.rs", "rattle/steps.py", "rattle/steps.py2", "cases.py", "print.sh", "rattle", "rattle/", "README.md"]


def some(chance):
    return random.random() < chance


def number(it):
    return it.to_bytes(2, "little")


def text(it):
    it = it.encode() if isinstance(it, str) else it
    return number(len(it)) + it


def long(it):
    it = it.encode() if isinstance(it, str) else it
    return len(it).to_bytes(4, "little") + it


def listed(them, of=text):
    return number(len(them)) + b"".join(of(it) for it in them)


def source():
    """A few lines that name a module, a file or a foreign function, or nearly do."""
    out = ""
    for _ in range(random.choice([0, 1, 2, 3])):
        name = random.choice(NAMES)
        out += random.choice(["", "", "  ", "// ", "/", "x ", "pub ", "é", "_"])
        out += random.choice(
            [f"mod {name};", f"mod\n{name}", f"mod {name}2;", f"amod {name};", f"mod/{name}", f'#[path = "{name}.rt"]', f'include!("{name}/mod.rt")', f"mod // {name}\n{name};"]
            + ['extern "C" fn f();', 'extern "Rattle" fn f();', "external", 'extern \n\t"Rattle"', "extern", 'extern"C"', 'extern\v"Rattle"', "mod", "}"]
        )
        out += random.choice(["\n", "\n", " ", ""])
    return out


def of_crate():
    paths = [it for it in dict.fromkeys(random.sample(PATHS, random.choice([1, 3, 5, 8])))]
    return b"\0" + text(random.choice(["rattle/a", "rattle/x/b"])) + listed(paths, lambda it: text(it) + long(source()) + random.randbytes(32))


def of_crates():
    def crate(_):
        return text(random.choice(["rattle/a", "rattle/x/b", "c"])) + listed(random.sample(PATHS, random.choice([0, 1, 4]))) + bytes([some(0.4)])

    return b"\1" + listed(range(random.choice([0, 1, 2, 3])), crate) + bytes([some(0.3)])


def printed(paths):
    paths = paths + random.choices(paths, k=2) if paths and some(0.3) else paths
    return long(b"\0".join(it.encode() for it in paths) + b"\0" * (some(0.9) if paths else 0))


def of_image():
    paths = ["a", "a.c", "a/b", "a/b/c", "ab", "b/c", "b"]
    return b"\2" + printed(random.sample(paths, random.randrange(len(paths)))) + listed(random.sample(paths, random.choice([1, 2, 3])))


def of_sources():
    folders = random.sample(["a", "b", "a/b", "x/c"], random.choice([1, 2, 3]))
    entries = []
    for at, folder in enumerate(folders):
        names = {it.split("/")[-1] for it in folders[:at]}
        deps = [it for it in folders[:at] if some(0.5)] if len(names) == at else []
        entries.append((folder, f"deps = [{', '.join(chr(34) + it + chr(34) for it in deps)}]\n" + random.choice(ENTRIES)))
    inside = [f"rattle/{folder}/{it}" for folder in folders for it in random.sample(INSIDE, 6)]
    files = random.sample(OURS, 3) + inside
    random.shuffle(files)
    only = [(random.randrange(len(folders)), random.choice(PATHS)) for _ in range(random.choice([0, 1, 4]))]
    whole = long(ROOT if some(0.95) else ROOT[:-2]) + listed(entries, lambda it: text(it[0]) + long(it[1]))
    return b"\3" + whole + printed(files) + listed(only, lambda it: number(it[0]) + text(it[1]))


def of_text():
    return b"\4" + long(source())


print()
for _ in range(150):
    case = b"".join(random.choice([of_crate, of_crate, of_crates, of_image, of_sources, of_text])() for _ in range(random.choice([1, 2])))
    # One that is cut off, too.
    print((case if some(0.95) else case[: random.randrange(len(case))]).hex())
