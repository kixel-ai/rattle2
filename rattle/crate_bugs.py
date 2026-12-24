"""Plants bugs in copies of the crates below a program, and checks that Rattle refuses each for its own reason, and nothing
else.

The bugs of a crate are each in a function of its own, so one proof shows all of them: a caller only sees contracts."""

import re
import sys
from pathlib import Path
from shutil import copytree

from mutants import check_all, prove

RATTLE = Path(__file__).resolve().parent


def declaration(folder, path, line):
    """The proof that is at this line."""
    for text in reversed((folder / path).read_text().splitlines()[:line]):
        if found := re.match(r"pub (\S+) ", text):
            return found[1]
    return f"{path}:{line}"


def refused(root, crates, crate, bugs):
    """Which goals Rattle can't prove of a crate with these bugs, and what it prints."""
    # The folder gives the crate its name.
    copy = root / crate
    for part in ["src", "specs", "lemmas", "proofs"]:
        if (RATTLE / crate / part).exists():
            copytree(RATTLE / crate / part, copy / part)
    for file, old, new, _ in bugs:
        source = copy / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} of {crate} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))
    below = [RATTLE / it for it in crates[: crates.index(crate)]]
    is_proved, printed = prove(root, *below, copy)
    goals = []
    for part in re.split(r"^error: ", printed, flags=re.M)[1:]:
        if name := re.match(r"`(\S+)` has goals", part):
            goals += [f"{name[1]}-{goal}" for goal in re.findall(r"^ +goal (\S+?),", part, re.M)]
        elif place := re.search(rf"--> /crates/{crate}/(proofs/\w+\.antt):(\d+)", part):
            goals.append(declaration(RATTLE / crate, place[1], int(place[2])))
    if is_proved == bool(goals):
        sys.exit(f"Rattle stopped for another reason:\n{printed}")
    return goals, printed


def check(folder, say, crates, crate, bugs):
    """What is wrong with the bugs of a crate, if anything."""
    failures = []
    goals, printed = refused(folder, crates, crate, bugs)
    for file, old, new, expected in bugs:
        found = [goal for goal in goals if goal.startswith(expected)]
        if found:
            what = new.strip().partition("\n")[0] or f"nothing for {old.strip()!r}"
            say(f"{crate}/{file}: {what}\n    refused, for {', '.join(found)}")
        else:
            failures.append(f"{file} of {crate} was proved with {new}\n{printed}")
        goals = [goal for goal in goals if goal not in found]
    if goals:
        failures.append(f"these of {crate} have no bug, but were refused: {goals}\n{printed}")
    return failures


def run(crates, bugs):
    """Checks the bugs of these crates, which are in the order that they are proved in. Of each crate, once or more: a file, what
    to replace, by what, and how the goals start that Rattle can't prove then."""
    # The last crate is below none of the others.
    check_all(check, [(crates, *it) for it in bugs], [RATTLE / it for it in crates[:-1]])
