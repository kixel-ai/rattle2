#!/usr/bin/env python3
"""Plants one bug at a time in a copy of `worker`. Rattle has to refuse each of `PROVED` for its own reason, and `TESTED`
are what no proof here covers, so that the cases have to notice them. With no bug all answers are the interpreter's."""

import shutil
import subprocess
import sys
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
OURS = RATTLE / "worker"
sys.path.insert(0, str(RATTLE))

from mutants import build, check_all, prove, sandbox  # noqa: E402

# name: file, what to replace, by what, and what Rattle has to say when it refuses it.
PROVED = {
    # The piece that was in a cell never goes back.
    "leaked_piece": ("shelf.rt", "Some(piece) => store.release(piece),", "Some(_) => {}", ["/crates/worker/proofs/Shelves.antt", "way.release.ensures.keeps", "has no field `release`"]),
    # A reader gets whatever group is there by now.
    "wrong_group": ("shelf.rt", "        if source.tag != tag {\n            return false;\n        }\n", "", ["/crates/worker/proofs/Shelves.antt", "shelf-impl-Shelf-share-known", "has no field `if-tag-tag`"]),
    # A reader skips groups, and nobody counts them.
    "uncounted_loss": ("cursor.rt", "            self.lost += to - self.next;\n", "", ["`cursor-impl-Cursor-skip_to` has goals", "the invariant of `Cursor` is ⟦counted : start + (taken + lost) ≡ next⟧", "the goal does not follow"]),
    # A reader leaves the lists while it is open, and never gets a group again.
    "forgotten_reader": (
        "engine.rt",
        "        seat.cursor = Some(cursor);\n        wake.park(&mut seat.at, &mut state.parked);\n        None",
        "        seat.cursor = Some(cursor);\n        None",
        ["a value that can't be dropped is lost here", "fn serve(&mut self, wake: Wake)"],
    ),
    # A track that another worker never hears of again.
    "forgotten_track": (
        "engine.rt",
        "            if message.is_some() && owes {\n                due.again(&mut to.is_due, link);\n            } else {\n                due.settle(&mut to.is_due);\n            }\n",
        "            if message.is_some() && owes {\n                due.again(&mut to.is_due, link);\n            }\n",
        ["a value that can't be dropped is lost here", "let due = Due::new(track);"],
    ),
}

TESTED = {
    # Whoever takes a track over starts from the wrong group.
    "stale_since": ("engine.rt", "epoch: state.epoch, next: state.since }", "epoch: state.epoch, next: state.log.next }"),
    # The track is marked as told while there is more to tell.
    "settled_early": ("engine.rt", "if message.is_some() && owes {", "if message.is_some() && owes && peer > 1 {"),
    # News of an older hand-over undoes a newer one.
    "old_epoch": ("engine.rt", "if epoch <= state.epoch || source >= self.workers {", "if source >= self.workers {"),
    # A worker that subscribed again is told to leave.
    "moved_kept": ("engine.rt", "        // Or it wouldn't ask here.\n        to.has_moved = false;\n", ""),
}


def comparison():
    """A `main` that compares the cases with the interpreter's answers."""
    mir = OURS / "mir"
    checks = []
    for case, answer in zip((mir / "cases.txt").read_text().splitlines(), (mir / "worker_cases.txt").read_text().splitlines(), strict=True):
        if 0 < len(case) <= 400:
            checks.append(f"    if cases::worker_cases(&{list(bytes.fromhex(case))}) != {answer} {{\n        return 1;\n    }}\n")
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
    crate = folder / "worker"
    plant(crate, bug)
    if name in PROVED:
        is_proved, printed = prove(folder, RATTLE / "slab", crate)
        if is_proved:
            failures.append(f"{name} was proved")
        elif not all(it in printed for it in bug[3]):
            failures.append(f"{name} was refused for another reason:\n{printed}")
        else:
            say(f"{name}: refused, with", *bug[3], sep="\n    ")
        return failures
    program = crate / "src" / "main.rt"
    text = program.read_text()
    program.write_text(text[: text.index("/// 0 if the cases")] + comparison())
    # Without proofs, so that it can run.
    build(folder, RATTLE / "slab", crate)
    status = subprocess.run(sandbox(folder, "/proofs/worker-unproved"), capture_output=True).returncode
    say(f"{name}: the comparison exits with {status}")
    if (status == 0) != (name == "none"):
        failures.append(f"the comparison should have {'passed' if name == 'none' else 'failed'} with {name}")
    return failures


check_all(check, [("none", None), *PROVED.items(), *TESTED.items()], [RATTLE / "slab"])
