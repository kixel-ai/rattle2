"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is a plan, what came of its steps and claims about some crates, as `src/replay.rt` reads it. The plans here are whole proofs,
as `snek/src/plan.rs` makes them, and in most of them one thing may be wrong."""

import copy
import random

random.seed(1)

LIBRARY = ["core", "os", "access", "global", "alloc", "heap", "std", "arena"]


def number(it):
    return it.to_bytes(2, "little")


def text(it):
    return number(len(it)) + it.encode()


def texts(them):
    return number(len(them)) + b"".join(map(text, them))


def some(chance):
    return random.random() < chance


def each(option, them):
    return [word for it in them for word in (option, it)]


def is_for_tests(path):
    if path.startswith("src/"):
        return False
    components = path.split("/")
    final = components[-1]
    if final.endswith(".antt"):
        final = final[:-5]
    components[-1] = final
    return "ForTests" in components


class Crate:
    def __init__(self, name, paths, below, of_program=()):
        self.name, self.below, self.is_foreign = name, below, False
        self.files = [[path, random.randbytes(32), path in of_program] for path in paths]

    def bytes(self):
        files = b"".join(text(path) + digest + bytes([flag]) for path, digest, flag in self.files)
        return text(self.name) + number(len(self.files)) + files + texts(self.below) + bytes([self.is_foreign])


class Plan:
    """The steps, and where each file in proofs/ comes from."""

    def __init__(self, crates, linux):
        self.crates, self.linux, self.steps, self.wrote = crates, linux, [], {}

    def step(self, one, kind, words, reads, outputs, files=()):
        inputs = {path: number(self.wrote[path]) for path in reads}
        inputs = {path: b"\1" + it for path, it in inputs.items()}
        inputs |= {f"crates/{one.name}/{path}": b"\0" + digest for path, digest, _ in files}
        command = ["stdlib/rattle", kind, "--output", outputs[0], *words]
        self.steps.append([int(one.name[1:]), command, inputs, outputs, False])
        self.wrote |= {path: len(self.steps) - 1 for path in outputs}

    def add(self, one, as_program):
        def files(*folders):
            return [it for folder in folders for it in one.files
                    if it[0].startswith(folder) and (as_program or not it[2]) and not is_for_tests(it[0])]

        def named(option, folder, name):
            called = [(name(it[0]), it[0]) for it in files(folder) if it[0].endswith(".antt")]
            return each(option, [f"{to}=crates/{one.name}/{path}" for to, path in called])

        def logic(name, libraries):
            words = ["--checked-logic", f"stdlib/checked_{name}", "--logic-hashes", f"stdlib/{name}.hashes"]
            return words + each("--logic", [f"{it}=stdlib/logic/{it}/src" for it in libraries])

        def of_library(end):
            return [f"stdlib/crates/{it}{end}" for it in LIBRARY]

        def below(end):
            return [f"proofs/{it}{end}" for it in one.below]

        def told(option, end):
            return each(option, [f"stdlib/crates/{it}{end}" for it in ("core", "std", "arena")] + below(end))

        def out(*ends):
            return [f"proofs/{one.name}{it}" for it in ends]

        named_so = ["--crate-name", one.name]
        proof = ["--threads", "12", *named_so]
        source = told("--interface", ".rti") + told("--codegen-interface", ".rtc")
        types = below(".rti") + below(".rtc")
        root = [f"crates/{one.name}/src/{'main' if as_program else 'lib'}.rt"]
        src = files("src/")
        contracts = each("--contracts", of_library(".contracts") + below(".contracts"))
        common = logic("logic", self.crates) + source + contracts
        stated = below(".contracts") + below(".contracts.below")

        def specs(option):
            words = named(option, "specs/", lambda it: it.removeprefix("specs/"))
            words += named(option, "lemmas/", lambda it: "Lemmas/" + it.removeprefix("lemmas/"))
            return words + named(option, "proofs/Impls", lambda it: "../" + it)

        proofs = named("--antt", "proofs/", lambda it: it.removeprefix("proofs/"))
        beside = files("specs/", "lemmas/", "proofs/Impls")
        self.step(one, "interface", [*named_so, "--codegen-output", *out(".rtc"), *source, *root], types, out(".rti", ".rtc"), src)
        self.step(one, "bodies", [*named_so, "--export-output", *out(".rtg"), *source, *root], types, out(".rtb", ".rtg"), src)
        if as_program:
            self.step(one, "theorem", proof + common + proofs + specs("--spec") + root, types + stated, out(".theorem"),
                      src + beside + files("proofs/"))
            words = proof + logic("linux_logic", self.linux)
            linked = each("--bodies", of_library(".rtb") + below(".rtb") + out(".rtb"))
            linked += of_library(".theorem") + below(".typing") + out(".theorem")
            reads = below(".rtb") + out(".rtb") + below(".typing") + out(".theorem")
            self.step(one, "verdict", words + ["--mir"] + linked, reads, out(".mir"))
            fast = random.choice([None, [], ["-O3", "--whole-program"]])
            if fast is not None:
                self.step(one, "verdict", words + fast + linked, reads, out(""))
            return
        own = out(*(".contracts" + it for it in ("", ".below", ".layouts", ".records")))
        library = ["--library-crates", ",".join(LIBRARY)]
        self.step(one, "contracts", proof + library + common + specs("--antt") + root, types + stated, own, src + beside)
        words = proof + common + ["--contracts", own[0]] + proofs + root
        self.step(one, "theorem", words, types + stated + [own[0], own[1], own[3]], out(".theorem"), src + files("proofs/"))
        words = proof + logic("logic", self.crates) + contracts + out(".theorem")
        self.step(one, "typing", words, below(".contracts") + below(".contracts.layouts") + out(".theorem"), out(".typing"))

    def bytes(self):
        each = b""
        for about, command, inputs, outputs, has_checkout in self.steps:
            read = b"".join(text(path) + it for path, it in sorted(inputs.items()))
            each += number(about) + texts(command) + number(len(inputs)) + read + texts(outputs) + bytes([has_checkout, 0, 0])
        # The compiler, and then the worker, the image tools and the sandbox.
        compiler, others = random.randbytes(32), random.randbytes(3 * 32)
        return compiler + text("sha256-") + text("commit") + others + number(len(self.steps)) + each


def spoil(plan, chain, needs):
    """One thing that a proof of these crates can't have, or that changes nothing."""
    step, one = random.choice(plan.steps), random.choice(chain)
    file = random.choice(one.files)
    kind = random.randrange(14)
    if kind == 0:
        file[1] = random.randbytes(32)
    elif kind == 1:
        one.files.remove(file)
    elif kind == 2:
        one.files.append([random.choice(["src/new.rt", "specs/New.antt", "proofs/New.antt", "proofs/ForTests/New.antt", "src/ForTests/new.rt", "lemmas/N", "README.md"]), bytes(32), False])
    elif kind == 3:
        one.is_foreign = True
    elif kind == 4:
        one.name = random.choice(["std", "arena", "c1", "C", "", "c/", "0c"])
    elif kind == 5 and one.below:
        one.below.pop()
    elif kind == 6:
        file[2] = not file[2]
    elif kind == 7:
        step[4] = True
    elif kind == 8:
        step[1].insert(random.randrange(2, len(step[1]) + 1), random.choice(["--tests", "--trial", "x"]))
    elif kind == 9:
        step[1][random.randrange(3, len(step[1]))] = "x"
    elif kind == 10 and step[2]:
        path = random.choice(list(step[2]))
        step[2][path] = b"\0" + bytes(32)
    elif kind == 11 and step[2]:
        del step[2][random.choice(list(step[2]))]
    elif kind == 12:
        needs.remove(random.choice(needs))
    else:
        random.shuffle(needs)


def case():
    count = random.choice([1, 1, 1, 1, 2, 2, 3])
    as_program = some(0.6)
    plan = Plan(["Base"], ["Base", "Linux"])
    chain = []
    for at in range(count):
        is_last = at + 1 == count and as_program
        paths = ["src/lib.rt", "src/a/b.rt", "lemmas/L.antt", "proofs/Impls/F.antt", "proofs/Lib.antt", "specs/Lib.antt", "snek.toml"]
        paths += ["lemmas/ForTests/L.antt", "proofs/ForTests.antt", "proofs/ForTestsExtra.antt", "proofs/Impls/ForTests.antt", "src/ForTests/a.rt"]
        paths = [it for it in paths if it == "src/lib.rt" or some(0.7)] + ["src/main.rt"] * is_last
        one = Crate(f"c{at}", paths, [it.name for it in chain], ["snek.toml"] if some(0.3) else ())
        chain.append(one)
        plan.add(one, is_last)
    needs = list(range(len(plan.steps)))
    # The verdict that writes the MIR.
    made = [id for id, step in enumerate(plan.steps) if "--mir" in step[1]]
    claim = b"\1" + number(made[0]) + text(plan.steps[made[0]][3][0]) if made else b"\0"
    seen = copy.deepcopy(chain)
    if some(0.75):
        spoil(plan, seen, needs)
    if some(0.1):
        claim = random.choice([b"\0", b"\2", b"\6", b"\1" + number(0) + text("proofs/c0.rti")])
    events = b""
    for id, step in enumerate(plan.steps):
        files = b"".join(text(it) + random.randbytes(32) for it in step[3])
        events += bytes([random.choice([1, 2])]) + number(id) + number(len(step[3])) + files
    logic = texts(plan.crates) + texts(plan.linux if some(0.95) else plan.crates)
    aim = claim + number(len(needs)) + b"".join(map(number, needs))
    subject = logic + number(len(seen)) + b"".join(it.bytes() for it in seen)
    return plan.bytes() + events + b"\5" + aim + b"\6" + subject + bytes([as_program ^ some(0.05)]) + aim


print()
for _ in range(30):
    whole = case()
    # Some end too early.
    print((whole[: random.randrange(len(whole))] if some(0.05) else whole).hex())
