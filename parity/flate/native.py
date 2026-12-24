#!/usr/bin/env python3
"""native.py [TRACK...]

Measures what a frame of each of moq's tracks takes with zlib-rs, with our codec through `mir2rs`, and with our codec as
Rattle compiles it at `-O3`: instructions and cycles in user space, from the difference of two runs. `just flate-native`
builds them all."""

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FOLDER = ROOT / ".tmp/flate/tracks"
FRAMES = {"telemetry": 256, "routes": 256, "stats": 256, "log": 256, "catalog": 64, "inflate": 32, "updates": 32}
# `perf` finds the counters in /sys.
SANDBOX = ["rattle/sandbox.sh", "--offline", "--read-proofs", "--ro-bind", "/sys", "/sys"]
# On one core, whose caches and counters are then the same for all.
CORE = "2"
# A run has this many frames more than the other.
MORE = 40_000


def counters():
    """Those of the fast cores, where a CPU has two kinds."""
    prefix = "cpu_core/{}/u" if Path("/sys/devices/cpu_core").exists() else "{}:u"
    return ",".join(prefix.format(it) for it in ["instructions", "cycles"])


def count(sandbox, command, track):
    """What it prints, and what it takes. `perf` runs in the sandbox, as starting that varies by more than some tracks take."""
    pinned = ["taskset", "-c", CORE, *sandbox]
    perf = [shutil.which("perf"), "stat", "-x", ",", "-e", counters(), *command]
    with (FOLDER / track).open("rb") as input:
        done = subprocess.run([*pinned, *perf], stdin=input, capture_output=True, text=True, check=True, cwd=ROOT)
    lines = [it.split(",") for it in done.stderr.splitlines() if "instructions" in it or "cycles" in it]
    return done.stdout, [int(it[0]) for it in lines]


def main(names):
    rust = str(ROOT / "parity/flate/target/release/parity-flate")
    ways = {
        "zlib-rs": lambda what, times, track: ([], [rust, "zlib-rs", what, times, track]),
        "mir2rs": lambda what, times, track: ([], [rust, "ours", what, times, track]),
        "Rattle -O3": lambda what, times, track: (SANDBOX, ["/proofs/flate_bench", what, times]),
    }
    FOLDER.mkdir(parents=True, exist_ok=True)
    subprocess.run([rust, "tracks", FOLDER], check=True)
    print(f"{'instructions / cycles per frame':32}" + "".join(f"{it:>20}" for it in ways))
    for what in ("deflate", "inflate"):
        for track in names or FRAMES:
            frames = FRAMES[track]
            times = MORE // frames
            cells, sizes = [], []
            for command in ways.values():
                (_, before), (size, after) = (count(*command(what, str(it), track), track) for it in (2, 2 + times))
                cells.append(" / ".join(f"{(b - a) / times / frames:,.0f}" for a, b in zip(before, after)))
                sizes.append(size)
            # The two of ours are the same program.
            assert sizes[1] == sizes[2], sizes
            print(f"{what + ' ' + track:32}" + "".join(f"{it:>20}" for it in cells), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
