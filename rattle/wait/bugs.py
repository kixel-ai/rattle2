#!/usr/bin/env python3
"""Plants one bug at a time in a copy of `wait`, and checks that Rattle refuses each for its own reason. The bugs that a
run can show also have to break `race`, which passes without one."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
OURS = RATTLE / "wait"
NOT_DROPPED = ["a value that can't be dropped is lost here"]

# name: file, what to replace, by what, what Rattle has to say when it refuses it, and whether `race` has to notice.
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


def main():
    failures = []
    with tempfile.TemporaryDirectory() as root:
        for name, bug in {"none": None, **BUGS}.items():
            # The folder gives the crate its name.
            crate = Path(root) / name / "wait"
            plant(crate, bug)
            if bug:
                proved = subprocess.run([RATTLE / "snek.sh", "prove", "--raw", crate], capture_output=True, text=True)
                printed = proved.stdout + proved.stderr
                if proved.returncode == 0:
                    failures.append(f"{name} was proved")
                elif not all(it in printed for it in bug[3]):
                    failures.append(f"{name} was refused for another reason:\n{printed}")
                else:
                    print(f"{name}: refused, with", *bug[3], sep="\n    ")
            if name in RUNS:
                # Without proofs, so that it can run.
                subprocess.run([RATTLE / "snek.sh", "prove", "--raw", "--unproved", crate, OURS / "race"], check=True)
                command = [RATTLE / "sandbox.sh", "--offline", "--proofs", "/proofs/race-unproved"]
                status = subprocess.run(command).returncode
                print(f"{name}: race exits with {status}")
                if (status == 0) != (name == "none"):
                    failures.append(f"race should have {'passed' if name == 'none' else 'failed'} with {name}")
    if failures:
        sys.exit("\n".join(failures))


main()
