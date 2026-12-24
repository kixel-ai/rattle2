"""Prints the median and range of each design's runs that `process.sh` left in a directory."""

import json
import statistics
import sys
from collections import defaultdict
from pathlib import Path

cells = defaultdict(list)
for run in Path(sys.argv[1]).glob("*-*-*"):
    design, workers, _ = run.name.rsplit("-", 2)
    (chat,) = run.glob("run.*/relay/current/*/*/chat")
    counts = json.loads((chat / "instructions/instructions.json").read_text())
    load = [json.loads(line) for line in (chat / "load.jsonl").read_text().splitlines()][-1]
    logs = "".join(log.read_text() for log in chat.glob("relay-*.log"))
    taken = max(int(line.split()[1]) for line in logs.splitlines() if line.startswith("taken "))
    cells[int(workers), design].append(
        dict(
            instructions=counts["instructions_per_frame"],
            # `task-clock` is in milliseconds.
            clock=counts["counters"]["task-clock"] * 1000 / counts["delivered_frames"],
            fps=counts["recv_fps"],
            share=taken / load["frames_recv"],
            lost=load["groups_lost"],
        )
    )

print("workers design             instructions/frame [range]   CPU us/frame [range]     frames/s  from the log  lost")
for (workers, design), runs in sorted(cells.items()):
    counts = [it["instructions"] for it in runs]
    clock = [it["clock"] for it in runs]
    print(
        f"{workers:7} {design:18} {statistics.median(counts):9,.0f} [{min(counts):,.0f} to {max(counts):,.0f}]"
        f"  {statistics.median(clock):6.2f} [{min(clock):.2f} to {max(clock):.2f}]"
        f"  {min(it['fps'] for it in runs):9,.0f}  {min(it['share'] for it in runs):11.1%}  {max(it['lost'] for it in runs)}"
    )
