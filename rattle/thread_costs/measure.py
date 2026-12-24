"""measure.py RATTLE RUST: what each mode costs for each time, as the median of some rounds, without what it costs to start."""

import subprocess
import sys
from pathlib import Path
from statistics import median

ROUNDS = 5
# Two cores that share a cache.
CORES = "4,5"
EVENTS = {
    "instructions:u": "instructions in it",
    "instructions:k": "in the kernel",
    "task-clock": "CPU ns",
    "ls_locks.all:u": "locked",
    "ls_dmnd_fills_from_sys.local_ccx:u": "lines from the shared cache",
}
MANY, FEW = 2_000_000, 20_000
MODES = {
    "Rattle": {
        # No turns at all, so that the others keep what their loop costs.
        "nothing": 0,
        **dict.fromkeys(("borrow", "arc", "send-number", "send-arc", "send-deferred", "field", "static", "key"), MANY),
        **dict.fromkeys(("join", "spawn", "promise"), FEW),
    },
    "Rust": {
        # No turns at all, so that the others keep what their loop costs.
        "nothing": 0,
        **dict.fromkeys(("awake-doorbell", "awake-signal", "awake-channel"), MANY),
        **dict.fromkeys(("asleep-doorbell", "asleep-signal", "asleep-channel"), FEW),
    },
}


def count(program: Path, mode: str, times: int) -> list[float]:
    # Rattle is code we don't trust, so what it compiles runs in its sandbox, and `perf` counts from outside.
    sandbox = ["rattle/sandbox.sh", "--offline", "--empty-home", "--ro-bind", str(program), "/program"]
    words = ["perf", "stat", "-x,", "-e", ",".join(EVENTS), "taskset", "-c", CORES, *sandbox, "/program", mode, str(times)]
    done = subprocess.run(words, capture_output=True, text=True, timeout=120)
    assert done.returncode == 0, done.stderr
    lines = [line.split(",") for line in done.stderr.splitlines() if line.count(",") > 3]
    assert len(lines) == len(EVENTS), done.stderr
    assert all(float(line[4]) > 99 for line in lines), f"a counter was shared: {lines}"
    # `perf` gives the clock in milliseconds.
    return [float(line[0]) * (1e6 if "clock" in line[2] else 1) for line in lines]


def main() -> None:
    programs = dict(zip(MODES, (Path(it).resolve() for it in sys.argv[1:]), strict=True))
    found: dict[tuple[str, str], list[list[float]]] = {}
    for _ in range(ROUNDS):
        for name, modes in MODES.items():
            for mode, times in modes.items():
                found.setdefault((name, mode), []).append(count(programs[name], mode, times))
    print("| each time | " + " | ".join(EVENTS.values()) + " |\n|---" * 1 + "|---:" * len(EVENTS) + "|")
    for (name, mode), rounds in found.items():
        start = [median(it) for it in zip(*found[name, "nothing"])]
        if mode == "nothing":
            continue
        each = [(median(it) - base) / MODES[name][mode] for it, base in zip(zip(*rounds), start)]
        print(f"| {name}: {mode} | " + " | ".join(f"{max(it, 0):,.1f}" for it in each) + " |")


main()
