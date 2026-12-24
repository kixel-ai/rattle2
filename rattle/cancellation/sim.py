"""Counts the instructions in user space that each version of `cancellation` takes to receive a frame.

`just cancellation-sim` runs it, after it has proven the program and compiled it at `-O3`. Starting the sandbox and the
program takes far more than a frame does, so this takes what more frames add. It keeps the lowest of a few counts.
"""

import subprocess
import sys

VERSIONS = ["steps", "async fn", "linear async fn around the steps"]
# The bytes of a frame, and the most that one read gives.
SHAPES = [(64, 64), (1200, 1200), (4096, 512), (4096, 64)]
# Enough that the noise of the start, a few hundred thousand instructions, is below 0.1%.
ADDED = 1_000_000_000
ROUNDS = 3


def count(version, frames, size, chunk):
    program = ["/proofs/cancellation", str(version), str(frames), str(size), str(chunk)]
    sandbox = ["rattle/sandbox.sh", "--offline", "--read-proofs", *program]
    ran = subprocess.run(
        ["perf", "stat", "-x,", "-e", "instructions:u", *sandbox], check=True, stderr=subprocess.PIPE, text=True
    )
    counts = [line.split(",") for line in ran.stderr.splitlines() if "instructions" in line]
    # Some processors have two kinds of cores, and count for each.
    found = [int(it[0]) for it in counts if it[0].isdigit()]
    if not found:
        sys.exit(f"perf counted nothing: {ran.stderr}")
    return sum(found)


def lowest(*args):
    return min(count(*args) for _ in range(ROUNDS))


print("| Frame, read | " + " | ".join(VERSIONS) + " |")
print("|---|" + "---:|" * len(VERSIONS))
for size, chunk in SHAPES:
    few = 10_000
    row = []
    for version in range(len(VERSIONS)):
        guess = (count(version, 10 * few, size, chunk) - count(version, few, size, chunk)) / (9 * few)
        added = int(ADDED / guess)
        row.append((lowest(version, few + added, size, chunk) - lowest(version, few, size, chunk)) / added)
    print(f"| {size}, {chunk} | " + " | ".join(f"{it:,.0f}" for it in row) + " |", flush=True)
