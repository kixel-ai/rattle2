#!/usr/bin/env python3
"""Plants bugs in copies of `wasm` and `mir2wasm`, and checks that

- Rattle proves the crates with each of UNSEEN, since no contract speaks of what a module computes. Only the comparison with
  Rattle's interpreter sees them, or the encoder below, which takes no instruction that isn't valid.
- Rattle refuses each of REFUSED, and nothing else. Each is in a function of its own, so one proof of a crate shows all of
  its bugs. There are none until a contract speaks of what a module computes."""

import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from shutil import copytree

OURS = Path(__file__).resolve().parent
RATTLE = OURS.parent
sys.path.insert(0, str(OURS / "tests"))
sys.dont_write_bytecode = True

from compiler import compile_all  # noqa: E402
from engines import ENGINES  # noqa: E402
from programs import PROGRAMS  # noqa: E402
from run import compare  # noqa: E402

# A crate, a file, what to replace, by what, the function that Rattle refuses then, and whether the engines see it.
REFUSED = []

# The same, with what the check says in place of the function.
UNSEEN = [
    # `<=` in place of `<`.
    ("mir2wasm", "ops.rt", "{ (0x49, 0x54) }", "{ (0x4d, 0x58) }", "cases are wrong"),
    # Takes the two variants of an enum with a niche for each other.
    ("mir2wasm", "body.rt", "let is_equal = guests.lowest == 1;", "let is_equal = guests.lowest != 1;", "cases are wrong"),
    # A variable in memory lies where another one is.
    ("mir2wasm", "body.rt", "align_up(add(self.used, layout.size)?, layout.align)?", "align_up(layout.size, layout.align)?",
     "cases are wrong"),
    # A loop runs once.
    ("mir2wasm", "body.rt", "                    self.emit(Instr::Branch(0))?;\n", "", "cases are wrong"),
    # The next field starts 4 bytes behind each, so it can lie in one that is wider.
    ("mir2wasm", "layout.rt", "self.end = add(offset, field.size)?;", "self.end = add(offset, 4)?;", "cases are wrong"),
    # Takes 64 bits for 32. No module comes of this.
    ("mir2wasm", "ops.rt", "(true, false) => Cast::Opcode(0xa7)", "(true, false) => Cast::Same", "aren't valid"),
]


def scratch():
    """A folder that is deleted after its `with`."""
    (RATTLE.parent / ".tmp").mkdir(exist_ok=True)
    return tempfile.TemporaryDirectory(dir=RATTLE.parent / ".tmp", prefix="mir2wasm-bugs.")


def snek(folder, *words):
    """Whether `snek` proves these, or builds them with --unproved, and what Rattle prints. The program goes into this
    folder, so it replaces no other's."""
    done = subprocess.run([RATTLE / "snek.sh", "prove", "--raw", "--out", Path(folder) / "proofs", *words], capture_output=True, text=True)
    # Then it can't tell, which is no refusal.
    if done.returncode not in (0, 1) and "error: " not in done.stdout:
        sys.exit(f"snek failed:\n{done.stdout}{done.stderr}")
    return done.returncode == 0, done.stdout + done.stderr


def copies(bugs, root):
    """Both crates with these bugs."""
    for crate in ("wasm", "mir2wasm"):
        for part in ("src", "specs", "proofs"):
            if (RATTLE / crate / part).exists():
                copytree(RATTLE / crate / part, Path(root) / crate / part)
    for crate, file, old, new, *_ in bugs:
        source = Path(root) / crate / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} of {crate} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))
    return [Path(root) / crate for crate in ("wasm", "mir2wasm")]


def prove(bugs, crates=2):
    """Whether Rattle proves the crates with these bugs, and what it prints."""
    with scratch() as root:
        return snek(root, *copies(bugs, root)[:crates])


def refusals(crate):
    """Checks which functions Rattle refuses in a crate with all of its bugs."""
    bugs = [it for it in REFUSED if it[0] == crate]
    if not bugs:
        return []
    is_proved, printed = prove(bugs, crates=1 if crate == "wasm" else 2)
    if is_proved:
        return [f"{crate} was proved with its bugs"]
    found = set(re.findall(r"^error: `(\S+)` has goals", printed, re.M))
    # Of a goal with a proof by hand, that proof doesn't check, which has the goal's name.
    for name, line in re.findall(rf"^ +--> /crates/{crate}/proofs/(\w+\.antt):(\d+)", printed, re.M):
        above = (RATTLE / crate / "proofs" / name).read_text().splitlines()[: int(line)]
        found.add(re.findall(r"^pub (\S+)", "\n".join(above), re.M)[-1])
    failures = []
    for *_, function, _ in bugs:
        mine = {it for it in found if it == function or it.startswith(f"{function}-")}
        found -= mine
        if mine:
            print(f"{crate}: refused, for", *sorted(mine))
        else:
            failures.append(f"{function} wasn't refused:\n{printed}")
    return failures + [f"{it} of {crate} has no bug, but was refused:\n{printed}" for it in found]


def compiled(bug):
    """What a compiler with this bug makes of our programs."""
    with scratch() as root:
        is_built, printed = snek(root, "--unproved", *copies([bug], root))
        if not is_built:
            sys.exit(f"it doesn't compile:\n{printed}")
        programs = [(it.exports, it.mir()) for it in PROGRAMS]
        return compile_all(programs, "mir2wasm-unproved", proofs=("--proofs-in", Path(root) / "proofs"))


def proofs():
    """What is wrong with what Rattle proves."""
    failures = refusals("wasm") + refusals("mir2wasm")
    is_proved, printed = prove(UNSEEN)
    if not is_proved:
        return [*failures, f"Rattle sees one of UNSEEN, so it belongs in REFUSED:\n{printed}"]
    print("Rattle proves the compiler with all of UNSEEN")
    return failures


def main():
    failures = []
    # The proofs and the engines run beside the builds.
    with ThreadPoolExecutor(1) as prover, ThreadPoolExecutor(6) as pool:
        proving = prover.submit(proofs)
        runs = []
        for bug in [*(it for it in REFUSED if it[5]), *UNSEEN]:
            messages, jobs = [], []
            for program, it in zip(PROGRAMS, compiled(bug)):
                if it.module is None:
                    messages.append(f"{program.name}: {it.message}")
                else:
                    jobs += [pool.submit(compare, it.module, program, engine) for engine in ENGINES]
            runs.append((bug, messages, jobs))
        for bug, said, jobs in runs:
            said += [it for job in jobs for it in job.result()]
            what = f"{bug[1]}: {(bug[3].strip() or 'without ' + bug[2].strip()).splitlines()[0]}"
            print(what, *(it[:160] for it in said), sep="\n    ")
            if not said or bug in UNSEEN and not any(bug[4] in it for it in said):
                failures.append(f"the engines don't see {what}")
        failures += proving.result()
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main()
