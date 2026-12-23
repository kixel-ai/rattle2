#!/usr/bin/env python3
"""Plants bugs in copies of `wasm` and `mir2wasm`, and checks that

- Rattle refuses each of REFUSED, and nothing else. Each is in a function of its own, so one proof of a crate shows all of
  its bugs. Engines see them too, but for those that our programs don't reach.
- Rattle proves the crates with each of UNSEEN, since no contract speaks of what a module computes. Only the comparison with
  Rattle's interpreter sees them, or the encoder below, which takes no instruction that isn't valid."""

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
REFUSED = [
    # Says that each number ends at its first byte.
    ("wasm", "leb.rt", "(value % 128) as u8 + 128", "(value % 128) as u8", "leb-write_unsigned", True),
    # The sign is a bit of the last byte, which this gives to the number.
    ("wasm", "leb.rt", "while rest >= 64 {", "while rest >= 128 {", "leb-write_signed", True),
    # A size that leaves out a byte.
    ("wasm", "section.rt", "    write_unsigned(out, bytes.len() as u64);",
     "    write_unsigned(out, (bytes.len() as u64).saturating_sub(1));", "section-write_sized", True),
    # Every function has the type of the first.
    ("wasm", "section.rt", "write_unsigned(out, index as u64);", "write_unsigned(out, 0);", "section-write_functions", True),
    # Every variable is an `i32`.
    ("wasm", "section.rt", "entries.push(val.code());", "entries.push(Val::I32.code());", "section-write_locals", True),
    # Without the alignment of a load or a store.
    ("wasm", "code.rt", "            with_index(out, align(opcode), offset);", "            write_unsigned(out, offset as u64);",
     "code-encode", True),
    # What follows the outermost construct never runs.
    ("wasm", "state.rt", "        self.is_dead = false;", "        self.is_dead = self.nesting.is_empty();",
     "state-impl-State-end", True),
    # Has the parameters again in place of the variables.
    ("wasm", "module.rt", "write_locals(&mut body, &self.locals[params..]);", "write_locals(&mut body, &self.locals[..params]);",
     "module-impl-Module-end_function", True),
    # Lets the first function be exported that isn't there. The compiler only exports those that it declared.
    ("wasm", "module.rt", "if function as usize >= self.signatures.len() ||", "if function as usize > self.signatures.len() ||",
     "module-impl-Module-export", False),
    # A module with one more byte.
    ("mir2wasm", "compile.rt", "        Ok(bytes) => Ok(bytes),",
     "        Ok(mut bytes) => {\n            bytes.push(0);\n            Ok(bytes)\n        }", "compile-compile", True),
    # Never ends. We don't run this one.
    ("mir2wasm", "text.rt", "            self.at += 1;\n", "", "text-impl-Reader-a-skip_line", False),
    # Reads past the end of the text, which stops the compiler.
    ("mir2wasm", "text.rt", "if at < self.text.len() { self.text[at] }", "if at <= self.text.len() { self.text[at] }",
     "text-impl-Reader-a-byte", False),
]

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


def prove(bugs, *options, crates=2):
    with tempfile.TemporaryDirectory() as root:
        command = [RATTLE / "snek.sh", "prove", "--raw", *options, *copies(bugs, root)[:crates]]
        done = subprocess.run(command, capture_output=True, text=True)
        return done.returncode == 0, done.stdout + done.stderr


def refusals(crate):
    """Checks which functions Rattle refuses in a crate with all of its bugs."""
    bugs = [it for it in REFUSED if it[0] == crate]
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
    is_built, printed = prove([bug], "--unproved")
    if not is_built:
        sys.exit(f"it doesn't compile:\n{printed}")
    return compile_all([(it.exports, it.mir()) for it in PROGRAMS], "mir2wasm-unproved")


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
    # The builds and proofs take turns, since they share a folder. The engines run beside them.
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
