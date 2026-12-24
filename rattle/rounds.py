#!/usr/bin/env python3
"""rounds.py CRATE

Plants the bugs that `CRATE/bugs.py` lists in copies of the crate, and checks that Rattle refuses each for its own reason, and
nothing else. The bugs of a round are each in a function of its own, so one proof shows all of them: a caller only sees
contracts."""

import re
import runpy
import subprocess
import sys
from pathlib import Path
from shutil import copytree

RATTLE = Path(__file__).resolve().parent
sys.path.insert(0, str(RATTLE))

from mutants import check_all, prove  # noqa: E402

NAME = sys.argv[1]
OURS = RATTLE / NAME
CRATES = subprocess.run([RATTLE / "snek.sh", "list", NAME], capture_output=True, text=True, check=True).stdout.split()
BELOW = [RATTLE / it for it in CRATES[:-1]]
ROUNDS = runpy.run_path(str(OURS / "bugs.py"))["ROUNDS"]


def declaration(path, line):
    """The proof that is at this line."""
    for text in reversed((OURS / path).read_text().splitlines()[:line]):
        if found := re.match(r"pub (\S+) ", text):
            return found[1]
    return f"{path}:{line}"


def refused(folder, bugs):
    """Which goals Rattle can't prove of the crate with these bugs, and what it prints."""
    # The folder gives the crate its name. A library is enough: the program only adds what the tests run.
    crate = folder / NAME
    for part in ["src", "specs", "lemmas", "proofs"]:
        if (OURS / part).exists():
            copytree(OURS / part, crate / part)
    (crate / "src/main.rt").unlink()
    for file, old, new, _ in bugs:
        source = crate / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))
    is_proved, printed = prove(folder, *BELOW, crate)
    goals = []
    for part in re.split(r"^error: ", printed, flags=re.M)[1:]:
        if name := re.match(r"`(\S+)` has goals", part):
            goals += [f"{name[1]}-{goal}" for goal in re.findall(r"^ +goal (\S+?),", part, re.M)]
        elif place := re.search(rf"--> /crates/{NAME}/(proofs/\w+\.antt):(\d+)", part):
            goals.append(declaration(place[1], int(place[2])))
    if is_proved == bool(goals):
        sys.exit(f"Rattle stopped for another reason:\n{printed}")
    return goals, printed


def check(folder, say, bugs):
    """What is wrong with the bugs of a round, if anything."""
    failures = []
    goals, printed = refused(folder, bugs)
    for file, old, new, expected in bugs:
        found = [goal for goal in goals if any(goal.startswith(it) for it in expected)]
        if found:
            say(f"{file}: {new.strip().partition(chr(10))[0] or 'nothing for ' + repr(old.strip().partition(chr(10))[0])}\n    refused, for {', '.join(found)}")
        else:
            failures.append(f"{file} was proved with {new}\n{printed}")
        goals = [goal for goal in goals if goal not in found]
    if goals:
        failures.append(f"these have no bug, but were refused: {goals}\n{printed}")
    return failures


check_all(check, [(bugs,) for bugs in ROUNDS], BELOW)
