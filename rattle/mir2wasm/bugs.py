#!/usr/bin/env python3
"""Plants bugs in copies of `mir2wasm`, each in its code and, for all but those of UNSEEN, in the spec that this code has to
keep to. A bug in the code alone would only show that the two differ. Checks that

- Rattle refuses each of REFUSED, in the proof that this spec does what Rattle's own semantics say.
- Rattle proves the crate with all of UNSEEN, which no proof speaks of.
- the comparison with Rattle's interpreter sees each bug by itself, or the encoder, which takes no instruction that isn't
  valid."""

import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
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


@dataclass(frozen=True)
class Bug:
    what: str
    # What to replace, by what, in this file.
    code: tuple[str, str, str]
    spec: tuple[str, str, str] | None = None
    # Which file's proof fails then.
    proof: str | None = None
    # What the engines or the encoder say.
    says: str = "cases are wrong"


REFUSED = [
    Bug(
        "`<=` in place of `<`",
        ("src/ops.rt", "{ (0x49, 0x54) }", "{ (0x4d, 0x58) }"),
        ("specs/Lower.antt", "BinaryOp.Lt signed = cond signed (0x48, 0x53) (0x49, 0x54)", "BinaryOp.Lt signed = cond signed (0x48, 0x53) (0x4d, 0x58)"),
        "Operators",
    ),
    Bug(
        "64 bits taken for 32",
        ("src/ops.rt", "(true, false) => Cast::Opcode(0xa7)", "(true, false) => Cast::Same"),
        ("specs/Lower.antt", "(cond (is_wide to) Same (Opcode 0xa7))", "(cond (is_wide to) Same Same)"),
        "Expressions",
        # No module comes of this.
        "aren't valid",
    ),
    Bug(
        "a loop that runs once",
        ("src/lower.rt", "                out.push(Instr::Branch(0));\n", ""),
        (
            "specs/Lower.antt",
            "InLoop (Then (body_code scope body (true ∷ labels) used) (Plain [ Branch 0 ]))",
            "InLoop (Then (body_code scope body (true ∷ labels) used) (Plain []))",
        ),
        "Statements",
    ),
    Bug(
        "a variable in memory where another one is",
        ("src/lower.rt", "align_up(add(used, layout.size)?, layout.align)?", "align_up(layout.size, layout.align)?"),
        ("specs/Lower.antt", "align_up (used + it.layout.size) it.layout.align", "align_up it.layout.size it.layout.align"),
        "Statements",
    ),
    Bug(
        "the two variants of an enum with a niche taken for each other",
        ("src/lower.rt", "let is_equal = guests.lowest == 1;", "let is_equal = guests.lowest == 0;"),
        ("specs/Lower.antt", "let is_equal = eqb guests.lowest 1 in", "let is_equal = eqb guests.lowest 0 in"),
        "Loads",
    ),
    Bug(
        "a field 4 bytes behind the last one, however wide that is",
        ("src/layout.rt", "self.end = add(offset, field.size)?;", "self.end = add(offset, 4)?;"),
        ("specs/Layouts.antt", "(next.end ≡ offset + field.size)", "(next.end ≡ offset + 4)"),
        "Rules",
    ),
]

UNSEEN = [
    Bug("`<=` read in place of `<`", ("src/ops.rt", 'b"lt" => Some(Binary::Lt)', 'b"lt" => Some(Binary::Le)')),
    Bug("a tag where the first field is", ("src/types.rt", "let start = front.tag.size;", "let start = 0;")),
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


def copies(edits, root):
    """The crate with these edits, and the one that it depends on."""
    copy = Path(root) / OURS.name
    for part in ("src", "specs", "proofs"):
        copytree(OURS / part, copy / part)
    for file, old, new in edits:
        text = (copy / file).read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        (copy / file).write_text(text.replace(old, new))
    return RATTLE / "wasm", copy


def refused(bug):
    """What is wrong with how Rattle refuses a bug."""
    with scratch() as root:
        is_proved, printed = snek(root, *copies([bug.code, bug.spec], root))
    # An error anywhere else than in a proof is a bug that doesn't compile.
    places = set(re.findall(rf"^ +--> /crates/{OURS.name}/(\S+?)(?:\.\w+):\d+", printed, re.M))
    if is_proved or f"proofs/{bug.proof}" not in places or any(not it.startswith("proofs/") for it in places):
        return [f"not refused in proofs/{bug.proof}.antt, {bug.what}:\n{printed}"]
    print(f"refused in {', '.join(sorted(places))}: {bug.what}")
    return []


def unseen():
    """What is wrong with what Rattle proves."""
    with scratch() as root:
        is_proved, printed = snek(root, *copies([it.code for it in UNSEEN], root))
    if not is_proved:
        return [f"Rattle sees one of UNSEEN, so it belongs in REFUSED:\n{printed}"]
    print("proven all the same:", *(it.what for it in UNSEEN), sep="\n    ")
    return []


def compiled(bug):
    """What a compiler with this bug makes of our programs."""
    with scratch() as root:
        is_built, printed = snek(root, "--unproved", *copies([bug.code], root))
        if not is_built:
            sys.exit(f"it doesn't compile:\n{printed}")
        programs = [(it.exports, it.mir()) for it in PROGRAMS]
        return compile_all(programs, "mir2wasm-unproved", proofs=("--proofs-in", Path(root) / "proofs"))


def seen(bug):
    """What the engines and the encoder say of a bug."""
    said = []
    for program, it in zip(PROGRAMS, compiled(bug)):
        if it.module is None:
            said.append(f"{program.name}: {it.message}")
        else:
            said += [wrong for engine in ENGINES for wrong in compare(it.module, program, engine)]
    print(f"seen, {bug.what}:", *(it[:160] for it in said), sep="\n    ")
    return [] if any(bug.says in it for it in said) else [f"the engines don't see {bug.what}"]


def main():
    with ThreadPoolExecutor(6) as pool:
        jobs = [pool.submit(unseen), *(pool.submit(refused, it) for it in REFUSED), *(pool.submit(seen, it) for it in [*REFUSED, *UNSEEN])]
        failures = [it for job in jobs for it in job.result()]
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main()
