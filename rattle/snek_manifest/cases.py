"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line has the file at the root, and then for each crate its folder and its file, each with its length before it in four bytes. They are
made up, and most have something wrong: in one file, or between them."""

import random

random.seed(1)

COMMIT = "0123456789abcdef0123456789abcdef01234567"
DIGEST = "0123456789abcdef" * 4
ROOT = [
    "",
    ['targets = ["host", "wasm32"]', 'repository = "kixel-ai/rattle2"'],
    "[rattle]",
    [f'commit = "{COMMIT}"', f'compiler = "{DIGEST}"'],
    "[rattle.stdlib]",
    ['release = "stdlib-1"', f'sha256 = "{DIGEST}"'],
    "[upstream.moq]",
    ['url = "https://github.com/moq-dev/moq"'],
    "[upstream.moq.pins]",
    [f'main = "{COMMIT}"', f'old = "{COMMIT}"'],
]
RS = ["[rs]", ['package = "a_b"', 'exports = ["a::b"]', 'interpreted = ["a::c"]', 'calls = "a::d"', 'shown = ["a"]', "avx2 = true", 'targets = ["asan"]']]
TABLES = [
    ["[rs.stand-ins]", ['a = "mod a {}"', 'b = ""']],
    ["[rs.wrappers]", ['"a::b" = ["host"]']],
    ["[[rs.benches]]", ['package = "x"', 'checkout = "moq.main"', 'pairs = [["a", "b"]]', "threads = []"]],
    ["[[rs.benches]]", ['harness = "x/y"', 'package = "x"', 'name = "z"']],
    ["[c]", ['opaque = ["a"]', 'sources = ["a.c"]', 'host = ["a"]', 'interpreted = ["a"]', 'calls = "a"', 'shown = ["a"]']],
    ["[c.exports]", ['f = "a::f"', 'e = "a::e"']],
    ["[c.imports]", ['g = "a::g"']],
    ["[js]", ['refused = ["a"]', 'calls = "a::e"']],
    ["[js.exports]", ['"a::f" = "f"', '"a::e" = "e"']],
    ["[js.vec]", ['any = ["a::g"]', 'copy = ["a::h"]', 'other = ["a::i"]', 'copied = ["u8"]', 'moved = ["a::T"]']],
    ["[foreign]", ['image = "rattle/link.sh"', 'sources = ["a", "b/c"]', 'axioms = "axioms.txt"', "stack = 65536"]],
    ["[oracle]", ['harness = "a/b"', 'checkout = "moq.main"', 'answers = "a.txt"', "count = 3", 'profile = "p"', 'test = "t"']],
    ["[oracle]", ['harness = "a/b"', 'ported = ["moq.main", "moq.old"]']],
    ["[oracle.files]", []],
    ['[oracle.files."moq.main"]', [f'"a/b.rs" = "{COMMIT}"']],
]
ODD = ["x = 1", "axioms = 1", 'deps = "a"', "stack = 4294967296", 'targets = ["ios"]', '"../a" = "b"', "[rs]", "[foreign]", "[no]", "[c.no]", "?", 'a = "é"']


def some(chance):
    return random.random() < chance


def crate(earlier, chance):
    deps = [it for it in earlier if some(0.4)]
    if some(chance):
        deps.append(random.choice(["a", "b", "no", "x/c", "d"]))
    lines = ["", [f"deps = [{', '.join(f'{chr(34)}{it}{chr(34)}' for it in deps)}]"] if deps or some(0.5) else []]
    kind = random.choice(["rs", "rs", "c", "js", "foreign", "none", "any"])
    if kind == "rs":
        lines += RS
    for table in TABLES:
        of = table[0].strip("[").split(".")[0].strip("]")
        if some(0.5 if of == kind or (of == "oracle" and some(0.5)) else 0.3 if kind == "any" else 0.02):
            lines += table
    return lines


def text(lines, chance):
    out = []
    for header, rows in zip(lines[::2], lines[1::2]):
        out.append(header)
        out += [it for it in rows if not some(chance)]
    if some(chance * 3):
        out.insert(random.randrange(len(out) + 1), random.choice(ODD))
    if some(chance * 2):
        out.append(random.choice(out))
    return "\n".join(out)


def case():
    chance = random.choice([0, 0, 0.03, 0.1])
    files = [text(ROOT, chance if some(0.3) else 0)]
    earlier = []
    for folder in random.sample(["a", "b", "x/c", "d", "y/a", "core", "9"], random.choice([0, 1, 2, 3, 4])):
        if folder in ("y/a", "core", "9") and not some(chance * 3):
            continue
        files += [folder, text(crate(earlier, chance), chance)]
        earlier.append(folder)
    return b"".join(len(it.encode()).to_bytes(4, "little") + it.encode() for it in files)


print()
for _ in range(90):
    print(case().hex())
