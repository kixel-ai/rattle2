#!/usr/bin/env python3
"""Plants one bug at a time in a copy of `comb`, and checks that Rattle refuses each for its own reason."""

import sys
from pathlib import Path
from shutil import copytree

OURS = Path(__file__).resolve().parent
RATTLE = OURS.parent
sys.path.insert(0, str(RATTLE))

from mutants import check_all, prove  # noqa: E402

# name: what to replace, by what, and what Rattle has to say when it refuses it.
BUGS = {
    # Reads past the end of a short buffer.
    "short_buffer": (
        "if buf.len() < comb.at || buf.len() - comb.at < comb.n {",
        "if buf.len() < comb.at {",
        ["`filter_in_place` has goals", "goal in_bounds-buf"],
    ),
    # Writes past the end of a short output.
    "short_output": (
        " || out.len() < comb.n {",
        " {",
        ["`filter_into` has goals", "goal in_bounds-out"],
    ),
    # Reads before the start of the buffer: the far tap is two samples before the period.
    "far_tap": (
        "if at < 2 || at - 2 < fade.old.period || at - 2 < fade.new.period {",
        "if at < 1 || at - 1 < fade.old.period || at - 1 < fade.new.period {",
        ["`comb` has goals", "goal invariant_of-"],
    ),
    # Fades over more samples than there are.
    "short_fade": (
        "    if fade.window.is_some() && n < OVERLAP {\n        return None;\n    }\n",
        "",
        ["`comb` has goals", "goal invariant_of-"],
    ),
    # Reads past the end of a short window.
    "short_window": (
        "if weights.len() == OVERLAP {",
        "if weights.len() <= OVERLAP {",
        ["impl-TryFrom-a-", "goal invariant_of-"],
    ),
    # Never ends.
    "endless": (
        "        done += 1;\n",
        "",
        ["`filter_into` has goals", "goal loop-done-smaller"],
    ),
}


def check(folder, say, name, old, new, reasons):
    """What is wrong with this bug, if anything."""
    failures = []
    # The folder gives the crate its name.
    crate = folder / "comb"
    for part in ["src", "proofs"]:
        copytree(OURS / part, crate / part)
    source = crate / "src/main.rt"
    text = source.read_text()
    if text.count(old) != 1:
        sys.exit(f"main.rt doesn't have this exactly once, so update bugs.py:\n{old}")
    source.write_text(text.replace(old, new))
    is_proved, printed = prove(folder, crate)
    if is_proved:
        failures.append(f"{name} was proved")
    elif not all(it in printed for it in reasons):
        failures.append(f"{name} was refused for another reason:\n{printed}")
    else:
        say(f"{name}: refused, with", *reasons, sep="\n    ")
    return failures


check_all(check, [(name, *bug) for name, bug in BUGS.items()])
