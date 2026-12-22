#!/usr/bin/env python3
"""Runs in the sandbox. Plants one bug at a time in a copy of `wait`, and checks that Rattle refuses each for its own
reason, and accepts the copy without one. The bugs that a run can show also have to break `race`."""

import re
import shutil
import subprocess
import sys
from pathlib import Path

OURS = Path("/ours/wait")
ROOT = Path("/tmp/bugs")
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
    """Copies the crate into a package of its own, with the bug if there is one."""
    for part in ["src", "specs", "proofs"]:
        shutil.copytree(OURS / part, folder / part)
    shutil.copy(OURS / "BUILD.bazel", folder)
    if bug:
        file, old, new = bug[:3]
        source = folder / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))


def edit(path, old, new):
    text = path.read_text()
    assert old in text, (path, old)
    path.write_text(text.replace(old, new))


def main():
    shutil.rmtree(ROOT, ignore_errors=True)
    for name, bug in {"none": None, **BUGS}.items():
        plant(ROOT / "bugs" / name, bug)
        if name in RUNS:
            # Without proofs, so that it can run.
            run = ROOT / "unproved" / name
            plant(run, bug)
            edit(run / "BUILD.bazel", 'name = "wait",', 'name = "wait",\n    proved = False,')
            shutil.copytree(OURS / "race", run / "race")
            edit(run / "race/BUILD.bazel", 'name = "race",', 'name = "race",\n    proved = False,')
            edit(run / "race/BUILD.bazel", '"//wait"', f'"//unproved/{name}:wait"')

    # `/ours` is read-only, so Bazel also looks for packages in our copies.
    build = ["bazel", "build", f"--package_path=%workspace%:{ROOT}"]
    subprocess.run([*build, "//bugs/none:wait", *(f"//unproved/{name}/race" for name in RUNS)], cwd="/ours", check=True)
    refused = [f"//bugs/{name}:wait" for name in BUGS]
    built = subprocess.run([*build, "--keep_going", *refused], cwd="/ours", capture_output=True, text=True)
    info = subprocess.run(["bazel", "info", "bazel-bin"], cwd="/ours", capture_output=True, text=True, check=True)
    binaries = Path(info.stdout.strip())

    # Bazel names the package once per failed step, before what that printed.
    blocks = {}
    for block in re.split(r"(?m)^ERROR: (?=\S*/BUILD\.bazel:)", built.stderr)[1:]:
        package = re.match(r"\S*?/bugs/(\w+)/BUILD\.bazel", block)
        if package:
            blocks[package[1]] = blocks.get(package[1], "") + block

    failures = []
    for name, bug in BUGS.items():
        reasons = bug[3]
        block = blocks.get(name, "")
        if not block:
            failures.append(f"bugs/{name} was proved")
        elif not all(it in block for it in reasons):
            failures.append(f"bugs/{name} was refused for another reason:\n{block}")
        else:
            print(f"{name}: refused, with", *reasons, sep="\n    ")
    for name in RUNS:
        status = subprocess.run([binaries / "unproved" / name / "race/race"]).returncode
        print(f"{name}: race exits with {status}")
        if (status == 0) != (name == "none"):
            failures.append(f"race should have {'passed' if name == 'none' else 'failed'} with {name}")
    if failures:
        sys.exit("\n".join(failures))


main()
