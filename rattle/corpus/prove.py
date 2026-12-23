"""prove.py PROGRAM...

Runs in the sandbox. Proves these programs of the repositories in third_party.tsv, which are at /third_party, and every
crate below them, with our pinned Rattle and standard library, into /proofs. PROGRAM is as in a label, such as
`@rattle_tls//cli:tlscli`. It takes the crates and options from their BUILD.bazel files, but allows no axiom, no
unproved module and no unproved crate, whatever those say. /proofs/verdicts/NAME.run is then the executable that the
verdict covers, at -O3 as their own rules build it.

A BUILD.bazel is a program too, so /proofs has to be a folder that none of our own proofs uses.
"""

import functools
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path[:0] = ["/ours", "/ours/corpus"]
import answers
import steps

# What we know of a crate's rule, so that we don't leave out what we don't.
KNOWN = {"deps", "const_eval", "o3", "whole_program", "visibility", "test_deps", "size", "srcs"}


class Theirs(steps.Crate):
    """A crate whose root may be a .rs file, as its rule allows."""

    @property
    def is_program(self):
        return not self.is_below

    @property
    def root(self):
        return self.their_root


def crates(label, known, made):
    """The crate at this label and all below it, each once and after its dependencies."""
    if label.startswith("//library/"):
        return known[label.rpartition(":")[2]]
    if label not in made:
        target = answers.target(label)
        if unknown := set(target.given) - KNOWN:
            sys.exit(f"error: {label} has {unknown}")
        deps = [crates(it, known, made) for it in answers.deps(target)]
        if target.crate in [it.name for it in made.values()] or target.crate in known:
            sys.exit(f"error: two crates have the name {target.crate}")
        crate = Theirs(target.crate, target.folder, steps.PROOFS / target.crate, deps, const_eval=target.given.get("const_eval", False))
        crate.is_below, crate.their_root = target.kind == "rattle_library", target.root
        made[label] = crate
    return made[label]


def main():
    known, made = steps.standard_library(Path("/none")), {}
    programs = [crates(it, known, made) for it in sys.argv[1:]]
    steps.VERDICTS.mkdir(exist_ok=True)
    with ThreadPoolExecutor(steps.STEPS) as pool:
        steps.prove_all(list(made.values()), pool)
        verdicts = []
        for program in programs:
            own = [it for it in program.below() if not it.is_library]
            read = [it.file(end) for it in own for end in ("rtb", "typing")] + [program.file("rtb"), program.file("theorem")]
            name = f"{program.name}.run"
            make = functools.partial(steps.verdict, program, steps.VERDICTS / name, "-O3", "--whole-program")
            verdicts.append(pool.submit(steps.once, steps.VERDICTS, name, steps.key_of(read, name), make))
        for it in verdicts:
            it.result()


main()
