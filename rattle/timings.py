#!/usr/bin/env python3
"""timings.py [ROUNDS]

Compares how long Anthropic's Rattle and our fork take to prove our crates: the first time (cold), after an edit of the
last crate, and with nothing changed (cached). The two take turns. CPU time says more than wall time on a busy host."""

import os
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

RATTLE = Path(__file__).resolve().parent
CRATES = {"spike": ["spike"], "wait and race": ["wait", "wait/race"], "paths": ["paths"], "kongest": ["kio", "rand_pcg", "kongest"]}


def prove(pin, proofs, folders):
    env = os.environ | {"RATTLE_PIN": pin, "RATTLE_PROOFS": str(proofs)}
    start = time.monotonic()
    done = subprocess.run([RATTLE / "prove.sh", *folders], env=env, capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"{done.stderr}error: {pin} failed")
    wall = time.monotonic() - start
    # Only the sandbox can see what its processes take.
    return wall, float(re.search(r"([\d.]+) s  of CPU time in all", done.stderr)[1])


def main():
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 3
    taken = {}
    # A round's proofs are too large to keep, or for a /tmp in memory.
    scratch = RATTLE.parent / ".tmp"
    scratch.mkdir(exist_ok=True)
    for number in range(rounds):
        for name, sources in CRATES.items():
            # Whoever goes first changes each round.
            for pin in ["upstream", "fork"][:: -1 if number % 2 else 1]:
                with tempfile.TemporaryDirectory(dir=scratch) as run:
                    folders = [Path(run) / Path(it).name for it in sources]
                    for source, folder in zip(sources, folders):
                        shutil.copytree(RATTLE / source, folder)
                    root = next(it for it in [folders[-1] / "src/main.rt", folders[-1] / "src/lib.rt"] if it.exists())
                    for state in ["cold", "edit", "cached"]:
                        if state == "edit":
                            root.write_text(root.read_text() + "\n// An edit.\n")
                        taken.setdefault((name, state, pin), []).append(prove(pin, Path(run) / "proofs", folders))
    print(f"Medians of {rounds} rounds, in seconds: Anthropic's -> ours\n")
    for name, state, pin in taken:
        if pin == "upstream":
            old, new = ([statistics.median(it) for it in zip(*taken[name, state, each])] for each in ["upstream", "fork"])
            print(f"{name:14} {state:7} wall {old[0]:6.2f} -> {new[0]:6.2f}   CPU {old[1]:6.2f} -> {new[1]:6.2f}")


main()
