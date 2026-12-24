#!/usr/bin/env python3
"""Plants one bug at a time in a copy of `wait`, and checks that Rattle refuses each for its own reason. The bugs that a
run can show also have to break `wait_race`, which passes without one."""

import shutil
import subprocess
import sys
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
OURS = RATTLE / "wait"
sys.path.insert(0, str(RATTLE))

from mutants import build, check_all, prove, sandbox  # noqa: E402

NOT_DROPPED = ["a value that can't be dropped is lost here"]

# name: file, what to replace, by what, what Rattle has to say when it refuses it, and whether `wait_race` has to notice.
BUGS = {
    # Trusts the poll, though the state may have changed since.
    "skip_gen": (
        "table.rt",
        """        if key.eval(&self.state) {
            return Registered::AlreadyMet;
        }
        self.waiters""",
        "        self.waiters",
        ["`table-impl-WaitTable-register` has goals", "goal invariant_of-self,", "goal returns-clause-waits,"],
        True,
    ),
    # Looks for whom to wake before the state has changed.
    "lost_wake": (
        "table.rt",
        """        self.state = next;
        self.ledger.append();
        take_woken(&mut self.waiters, &next)
""",
        """        let old = self.state;
        self.state = next;
        self.ledger.append();
        take_woken(&mut self.waiters, &old)
""",
        ["`table-impl-WaitTable-change` has goals", "goal returns-clause-woken,", "expected type `NoneLost "],
        True,
    ),
    # Wakes everyone, as if the source had closed.
    "spurious_wake": (
        "table.rt",
        "take_woken(&mut self.waiters, &next)",
        "take_woken(&mut self.waiters, &State { closed: true, ..next })",
        ["`table-impl-WaitTable-change` has goals", "goal returns-clause-woken,", "expected type `NoneSpurious "],
        False,
    ),
    # Loses each ticket.
    "dropped_ticket": (
        "ticket.rt",
        "Some(ticket) = left.pop() {\n        ticket.deliver(dispatch);\n",
        "Some(_ticket) = left.pop() {\n",
        NOT_DROPPED,
        False,
    ),
    # Loses all the tickets of a change.
    "dropped_tickets": (
        "signal.rt",
        "        deliver_all(tickets, dispatch);\n        Ok(version)",
        "        Ok(version)",
        NOT_DROPPED,
        False,
    ),
}


RUNS = ["none", *(name for name, bug in BUGS.items() if bug[4])]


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
    crate = folder / "wait"
    plant(crate, bug)
    if bug:
        is_proved, printed = prove(folder, crate)
        if is_proved:
            failures.append(f"{name} was proved")
        elif not all(it in printed for it in bug[3]):
            failures.append(f"{name} was refused for another reason:\n{printed}")
        else:
            say(f"{name}: refused, with", *bug[3], sep="\n    ")
    if name in RUNS:
        # Without proofs, so that it can run.
        build(folder, crate, OURS / "wait_race")
        # One run can miss a wake that is lost only sometimes.
        runs = sandbox(folder, "bash", "-euc", "for _ in {1..20}; do /proofs/wait_race-unproved; done")
        status = subprocess.run(runs, capture_output=True).returncode
        say(f"{name}: wait_race exits with {status}")
        if (status == 0) != (name == "none"):
            failures.append(f"wait_race should have {'passed' if name == 'none' else 'failed'} with {name}")
    return failures


check_all(check, [("none", None), *BUGS.items()])
