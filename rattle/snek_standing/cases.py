"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is a plan, what a schedule of it is told, and what is asked of its claims and records and of a crate's sources, as `src/replay.rt`
reads it. The plans
here only look like those of a library that calls foreign code or of one that doesn't. `parity/tests/standing` has whole ones."""

import hashlib
import random

random.seed(1)

ONLY_LOOK = 2
AXIOMS = ["axiom a::f, of the symbol `f`\n    takes 1\n", "axiom b::g\n", "axiom, of the symbol `x`\n", "axiom c, of the symbo", " axiom d\n", "\n"]
NAMES = ["a", "b", "ab", "mod", "c_1"]
PATHS = ["src/a.rt", "src/b.rt", "src/a/mod.rt", "src/a/b.rt", "src/ab.rt", "src/mod.rt", "src/c_1.rt", "src/.rt", "src/a.txt", "src/a", "specs/a.rt"]


def number(it):
    return it.to_bytes(2, "little")


def text(it):
    return number(len(it)) + it.encode()


def texts(them):
    return number(len(them)) + b"".join(map(text, them))


def some(chance):
    return random.random() < chance


def maybe(it):
    return b"\0" if it is None else b"\1" + it


def of_parts(parts):
    return hashlib.sha256(b"".join(len(it).to_bytes(8, "little") + it for it in parts)).digest()


class Step:
    def __init__(self, id, inputs):
        self.name, self.is_trial = f"a.{id}", some(0.2)
        self.command, self.inputs, self.wrote = ["/stdlib/rattle", random.choice(["a", "b"])], inputs, [f"/{id}"]
        # What it reads, if all of that is known at the start.
        self.files = {path: it[1:] for path, it in inputs.items() if it[0] == 0}

    def bytes(self):
        read = b"".join(text(path) + it for path, it in self.inputs.items())
        return number(0) + texts(self.command) + number(len(self.inputs)) + read + texts(self.wrote) + bytes(3)

    def keys(self, parts):
        toolchain = of_parts([b"snek 1", *parts])
        words = [of_parts([it.encode() for it in them]) for them in (self.command, self.wrote)]
        command = of_parts(words)
        files = of_parts([it for path, hash in sorted(self.files.items()) for it in (path.encode(), hash)])
        return [toolchain, command, of_parts([toolchain, command, files])]


def record(steps, parts):
    """What an earlier run may have written, of steps that mostly are as they were."""
    out = b""
    kept = [it for it in steps if some(0.9)]
    for it in kept:
        keys, files = it.keys(parts), dict(it.files)
        if some(0.3):
            keys[random.randrange(3)] = random.randbytes(32)
        if some(0.2):
            files[random.choice(["/ours/0", "/ours/1", "/was"])] = random.randbytes(32)
        read = b"".join(text(path) + hash for path, hash in files.items())
        out += text(it.name) + b"".join(keys) + number(len(files)) + read + bytes([some(0.5)])
    return bytes([random.randrange(5)]) + texts([]) + number(len(kept)) + out


def subject():
    files = b"".join(text(it) + random.randbytes(32) + b"\0" for it in ["src/lib.rt", "specs/Lib.antt"])
    one = text("a") + number(2) + files + texts([]) + bytes([some(0.7)])
    return texts(["Base"]) + texts(["Base", "Linux"]) + number(1) + one + bytes([some(0.3)])


def role():
    kind = random.randrange(3)
    if kind == 0:
        return b"\0"
    if kind == 1:
        return b"\1" + text("image.sh") + number(0) + text("a.axioms") + b"\0" + number(256)
    return b"\2" + random.randbytes(32) + number(256) + texts(["a"])


def source():
    """A few lines that name a module, a file or a foreign function, or nearly do."""
    out = ""
    for _ in range(random.choice([0, 1, 2, 3])):
        name = random.choice(NAMES)
        out += random.choice(["", "", "  ", "// ", "/", "x ", "pub ", "é", "_", '"https://a"; ', "/* a */", "/* /* */ ", "*/", "'\"' ", "'\\'' ", 'r#"//"#', "'a "])
        out += random.choice(
            [f"mod {name};", f"mod\n{name}", f"mod {name}2;", f"amod {name};", f"mod/{name}", f'#[path = "{name}.rt"]', f'include!("{name}/mod.rt")', f"mod // {name}\n{name};"]
            + ['extern "C" fn f();', 'extern "Rattle" fn f();', "external", 'extern \n\t"Rattle"', "extern", 'extern"C"', 'extern\v"Rattle"', "externé", "mod", "}"]
        )
        out += random.choice(["\n", "\n", " ", ""])
    return out.encode()


def sources():
    """The files of a crate, mostly of one that is a library and a program."""
    paths = [it for it in ["src/lib.rt", "src/main.rt"] if some(0.9)] + random.sample(PATHS, random.choice([1, 3, 5, 8]))
    random.shuffle(paths)
    texts = [(it, source()) for it in paths]
    return b"\x0b" + number(len(texts)) + b"".join(text(path) + len(it).to_bytes(4, "little") + it for path, it in texts)


def case():
    count = random.choice([1, 2, 3, 4])
    # The toolchain header carries compiler, stdlib, checkout, worker, image
    # tools and sandbox digests, in that order.
    parts = [random.randbytes(32), b"sha256-", b"", random.randbytes(32), random.randbytes(32), random.randbytes(32)]
    steps = []
    for id in range(count):
        inputs = {f"/ours/{id}": b"\0" + random.randbytes(32)} if some(0.8) else {}
        for source in range(id):
            if some(0.2):
                inputs[f"/{source}"] = b"\1" + number(source)
        steps.append(Step(id, inputs))
    head = parts[0] + text("sha256-") + text("commit") + parts[3] + parts[4] + parts[5] + number(count) + b"".join(it.bytes() for it in steps)
    policy = random.choice([0, 1, ONLY_LOOK, ONLY_LOOK])
    head += b"".join(number(0) + number(random.choice([0, 1, 1, 2, 9])) + bytes([not it.is_trial]) for it in steps) + bytes([policy]) + number(4)
    damage = [text("cut") if some(0.2) else None for _ in steps]
    head += b"".join(text(it.name) + bytes([it.is_trial]) + maybe(how) for it, how in zip(steps, damage))
    events = b""
    for _ in range(count + 1):
        events += b"\0" * (count + 1)
        for id, it in enumerate(steps):
            files = number(1) + text(it.wrote[0]) + random.randbytes(32)
            events += random.choice([b"\1" + number(id) + files, b"\2" + number(id), b"\2" + number(id)])
            events += random.choice([b"\3" + number(id) + files, b"\3" + number(id) + files, b"\4" + number(id)])
    for _ in range(4):
        needs = random.sample(range(count), random.randrange(count + 1))
        claim = random.choice([b"\0", b"\2", b"\3" + number(0) + text("/proofs/a.axioms"), b"\5", b"\6", b"\7" + number(0) + text("proofs/a.printed")])
        aim = claim + number(len(needs)) + b"".join(map(number, needs))
        last = maybe(record(steps, parts) if some(0.8) else None)
        events += b"\7" + subject() + role() + aim + last
        events += b"\x08" + subject() + role() + aim
        events += b"\x0a" + aim + bytes([policy == 1, random.randrange(5)]) + texts(["f"]) + last
    axioms = "".join(random.choice(AXIOMS) for _ in range(random.randrange(5)))
    digest = hashlib.sha256(axioms.encode()).digest() if some(0.9) else bytes(32)
    events += b"".join(sources() for _ in range(6))
    return head + events + b"\x09" + maybe(digest) + text(axioms) + b"\6"


print()
for _ in range(40):
    whole = case()
    # Some end too early.
    print((whole[: random.randrange(len(whole))] if some(0.05) else whole).hex())
