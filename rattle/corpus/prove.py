"""prove.py PROGRAM...

Runs in the sandbox. Proves these programs of the repositories in third_party.tsv, which are at /third_party, and every
crate below them, with our pinned Rattle and standard library, into /proofs. PROGRAM is as in a label, such as
`@rattle_tls//cli:tlscli`. It takes the crates and options from their BUILD.bazel files, but allows no axiom, no
unproved module and no unproved crate, whatever those say. /proofs/verdicts/NAME.run is then the executable that the
verdict covers, at -O3 as their own rules build it.

A BUILD.bazel is a program too, so /proofs has to be a folder that none of our own proofs uses.
"""

import shutil
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path[:0] = ["/ours", "/ours/corpus"]
import answers
import steps
from steps import STDLIB, each, names, proof, rattle

PROOFS = steps.PROOFS
VERDICTS = PROOFS / "verdicts"
# What we know of a crate's rule, so that we don't leave out what we don't.
KNOWN = {"deps", "const_eval", "o3", "whole_program", "visibility", "test_deps", "size", "srcs"}
# What a crate above reads of one, in its steps up to its typing.
SHARED = ["rti", "rtc", "contracts", "contracts.below", "contracts.layouts"]


class Theirs(steps.Crate):
    """A crate whose root may be a .rs file, or a program's."""

    is_program: bool
    their_root: Path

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
        crate = Theirs(target.crate, target.folder, PROOFS / target.crate, deps, const_eval=target.given.get("const_eval", False))
        crate.is_program, crate.their_root = target.kind != "rattle_library", target.root
        made[label] = crate
    return made[label]


def is_theirs(crate):
    return isinstance(crate, Theirs)


def key_of(files, *words):
    return steps.key_of([Path(__file__), *files], *words)


def key_of_crate(crate):
    """Names all that a crate's own steps read, which is nothing of the bodies or proofs of the crates below it."""
    read = sorted(it for it in crate.source.glob("**/*") if it.is_file())
    return key_of(read + [it.file(end) for it in crate.below() if is_theirs(it) for end in SHARED])


def is_made(folder, name, key):
    """Whether the outputs of this name are there and made from the same. If not, it deletes them, their key first."""
    record = folder / f"{name}.key"
    if record.exists() and record.read_text() == key:
        print(f" cached    {name}", file=sys.stderr)
        return True
    for old in [record, folder / name, *folder.glob(f"{name}.*")]:
        if old.is_dir() and not old.is_symlink():
            shutil.rmtree(old)
        else:
            old.unlink(missing_ok=True)
    return False


def prove(crate, pool):
    """Compiles a crate and writes what those above it read. Its theorem may take longer, in the Future."""
    interfaces = each("--interface", [it.file("rti") for it in crate.deps])
    layouts = each("--codegen-interface", [it.file("rtc") for it in crate.deps])
    source, named = [*interfaces, *layouts, crate.root], ["--crate-name", crate.name]
    compiled = [
        pool.submit(rattle, "interface", crate.file("rti"), *named, "--codegen-output", crate.file("rtc"), *source),
        pool.submit(rattle, "bodies", crate.file("rtb"), *named, "--export-output", crate.file("rtg"), *source),
    ]
    logic = ["--checked-logic", STDLIB / "checked_logic", *steps.logic_words("logic")]
    library = [it for it in crate.below() if not is_theirs(it)]
    contracts = each("--contracts", [it.file("contracts") for it in dict.fromkeys(library + crate.deps)])
    # Rattle needn't track what it reads, since any change runs all of the crate's steps again.
    common = [*logic, *interfaces, *(layouts if crate.const_eval else []), *contracts, "--untracked"]
    proofs = each("--antt", [f"{it.relative_to(crate.source / 'proofs')}={it}" for it in steps.antt_files(crate, "proofs")])

    def theorem():
        if crate.is_program:
            # Its theorem checks its contracts, and its verdict its types.
            proof("theorem", crate.file("theorem"), *named, *common, *proofs, *each("--spec", steps.specs(crate)), crate.root)
            return
        proof("theorem", crate.file("theorem"), *named, *common, "--contracts", crate.file("contracts"), *proofs, crate.root)
        below = each("--contracts", [it.file("contracts") for it in crate.below()])
        proof("typing", crate.file("typing"), *named, *logic, *below, crate.file("theorem"))

    if not crate.is_program:
        proof("contracts", crate.file("contracts"), *names(crate, library), *common, *each("--antt", steps.specs(crate)), crate.root)
    for it in compiled:
        it.result()
    return pool.submit(theorem)


def prove_all(crates, pool):
    """Proves the crates that have changed, or whose dependencies' contracts or interfaces have. Each gets a key only after
    all below it are proved, since they come first here."""
    running = []
    for crate in crates:
        key = key_of_crate(crate)
        if not is_made(PROOFS, crate.name, key):
            running.append((crate, key, prove(crate, pool)))
    for crate, key, proved in running:
        proved.result()
        if key_of_crate(crate) != key:
            sys.exit(f"error: {crate.name} changed while it was proved, so run this again")
        Path(crate.file("key")).write_text(key)


def judge(program):
    """Gives a program whose crates are all proved the verdict for its executable."""
    crates = [*program.below(), program]
    own = [it for it in crates if is_theirs(it)]
    name = f"{program.name}.run"
    key = key_of([it.file(end) for it in own for end in ("rtb", "theorem" if it is program else "typing")], name)
    if is_made(VERDICTS, name, key):
        return
    # A verdict checks the types of what it takes from the standard library, and of the program.
    theorems = [it.file("typing" if it in own and it is not program else "theorem") for it in crates]
    logic = ["--checked-logic", STDLIB / "checked_linux_logic", *steps.logic_words("linux_logic")]
    bodies = each("--bodies", [it.file("rtb") for it in crates])
    proof("verdict", VERDICTS / name, "--crate-name", program.name, *logic, "-O3", "--whole-program", *bodies, *theorems)
    (VERDICTS / f"{name}.key").write_text(key)


def main():
    known, made = steps.standard_library(Path("/none")), {}
    programs = [crates(it, known, made) for it in sys.argv[1:]]
    VERDICTS.mkdir(exist_ok=True)
    with ThreadPoolExecutor(steps.STEPS) as pool:
        prove_all(list(made.values()), pool)
        for it in [pool.submit(judge, it) for it in programs]:
            it.result()


main()
