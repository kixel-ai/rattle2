#!/usr/bin/env python3
"""Plants one bug at a time in a copy of `slab`, and checks that Rattle refuses each for its own reason. Then it runs the
copy without proofs on some of the interpreter's inputs. With no bug all answers are the interpreter's, and each bug has to
change one."""

import shutil
import subprocess
import sys
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
OURS = RATTLE / "slab"
sys.path.insert(0, str(RATTLE))

from mutants import build, check_all, prove, sandbox  # noqa: E402

# name: file, what to replace, by what, and what Rattle has to say when it refuses it.
BUGS = {
    # Empties a slab as soon as one of its readers is done.
    "reclaimed_early": (
        "store.rt",
        "slab.readers = slab.readers.saturating_sub(1);\n",
        "slab.readers = slab.readers.saturating_sub(1);\n            slab.published = 0;\n",
        ["expected type `known.in-Some.field-0.new.published ≡ known.in-Some.field-0.old.published`", "has type `known.in-Some.field-0.new.published ≡ 0`"],
    ),
    # A reader that nobody counts, so its slab is used again while it reads.
    "uncounted_reader": (
        "store.rt",
        "        slab.readers = slab.readers.checked_add(1)?;\n        Some(SliceRef { slab: piece.slab",
        "        slab.readers = slab.readers.checked_add(1)?;\n        slab.readers -= 1;\n        Some(SliceRef { slab: piece.slab",
        ["let readers : t.readers ≡ s.readers + 1 = grind", "found no proof"],
    ),
    # Writes over the last byte that is published.
    "changed_prefix": (
        "store.rt",
        "split_at_mut(self.published);",
        "split_at_mut(self.published.saturating_sub(1));",
        ["/crates/slab/proofs/Stores.antt", "grind (more)", "found no proof"],
    ),
    # Writes one byte more than a slab has.
    "one_too_many": (
        "store.rt",
        "self.bytes.len() - self.published\n",
        "self.bytes.len() - self.published + 1\n",
        ["`store-impl-Slab-room` has goals", "goal returns,", "- args.self.now.published) + 1"],
    ),
    # Lends more than the piece has.
    "slice_unchecked": ("store.rt", "piece.len - start < len {", "piece.len < len {", ["`omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at"]),
    # Loses all but one piece of what it evicts, so their slabs are never used again.
    "leaked_pieces": (
        "cache.rt",
        "let mut pieces = taken.pieces;\n",
        "let mut pieces = taken.pieces;\n        pieces.truncate(1);\n",
        ["the two types differ only where one has `known.borrow-truncate.new`", "record { out = out_taken"],
    ),
    # Evicts a group with a pin.
    "evicted_pinned": ("arena.rt", "self.edge || self.pins > 0", "self.edge", ["`arena-impl-Meta-is_kept` has goals", "result = args.self.now.edge"]),
}


def comparison():
    """A `main` that compares the shorter cases with the interpreter's answers."""
    mir = OURS / "mir"
    cases = (mir / "cases.txt").read_text().splitlines()
    checks = []
    for name in ["store_cases", "cache_cases"]:
        for case, answer in zip(cases, (mir / f"{name}.txt").read_text().splitlines(), strict=True):
            if 40 <= len(case) <= 160:
                checks.append(f"    if cases::{name}(&{list(bytes.fromhex(case))}) != {answer} {{\n        return 1;\n    }}\n")
    return "fn main() -> u8 {\n" + "".join(checks) + "    0\n}\n"


def plant(folder, bug):
    """Copies the crate into this folder, with the bug if there is one."""
    for part in ["src", "specs", "proofs"]:
        shutil.copytree(OURS / part, folder / part)
    if bug:
        file, old, new = bug[:3]
        source = folder / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))


def check(folder, say, name, bug):
    """What is wrong with this bug, if anything."""
    failures = []
    # The folder gives the crate its name.
    crate = folder / "slab"
    plant(crate, bug)
    if bug:
        is_proved, printed = prove(folder, crate)
        if is_proved:
            failures.append(f"{name} was proved")
        elif not all(it in printed for it in bug[3]):
            failures.append(f"{name} was refused for another reason:\n{printed}")
        else:
            say(f"{name}: refused, with", *bug[3], sep="\n    ")
    program = crate / "src" / "main.rt"
    text = program.read_text()
    program.write_text(text[: text.index("/// 0 if the cases")] + comparison())
    # Without proofs, so that it can run.
    build(folder, crate)
    status = subprocess.run(sandbox(folder, "/proofs/slab-unproved"), capture_output=True).returncode
    say(f"{name}: the comparison exits with {status}")
    if (status == 0) != (name == "none"):
        failures.append(f"the comparison should have {'passed' if name == 'none' else 'failed'} with {name}")
    return failures


check_all(check, [("none", None), *BUGS.items()])
