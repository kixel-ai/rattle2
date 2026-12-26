"""Runs in the sandbox, and only `snek` starts it: PROGRAMS ENTRIES [LACKED...]

Prints the same as count.sh for each program, with nanoseconds that all its threads had a CPU, for user and system, and
then the same by the clock. The programs take turns, so that what else this host does slows all of them, and the least
of their times counts. Only the first program has the entries LACKED.
"""

import os
import sys
import time

ROUNDS = 10
# A pass has to last long beside the start of a process, which takes about a millisecond.
LEAST = 20_000_000


def run(program, entry, passes):
    """The nanoseconds that it took: of the CPU and by the clock."""
    path = f"/programs/{program}"
    out = (os.POSIX_SPAWN_OPEN, 1, "/tmp/total", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    start = time.monotonic_ns()
    child = os.posix_spawn(path, [path, f"/cases/{entry}.txt", str(entry), str(passes)], {}, file_actions=[out])
    _, status, used = os.wait4(child, 0)
    elapsed = time.monotonic_ns() - start
    if status:
        sys.exit(f"program {program} failed on entry {entry}: {os.waitstatus_to_exitcode(status)}")
    return round((used.ru_utime + used.ru_stime) * 1e9), elapsed


def main():
    programs, entries, *lacked = map(int, sys.argv[1:])
    with open("/proofs/measured", "w") as measured:
        for entry in range(entries):
            having = range(1 if entry in lacked else programs)
            passes = 1
            while run(0, entry, passes)[0] < LEAST:
                passes *= 2
            idle, busy = ([[] for _ in having] for _ in range(2))
            for _ in range(ROUNDS):
                for it in having:
                    idle[it].append(run(it, entry, 0))
                    busy[it].append(run(it, entry, passes))
            for it in having:
                run(it, entry, 1)
                with open("/tmp/total") as total:
                    answer = total.read().strip()
                (cpu, elapsed), (cpu_idle, elapsed_idle) = (map(min, zip(*of[it])) for of in (busy, idle))
                print(it, entry, passes, cpu, cpu_idle, answer, elapsed, elapsed_idle, file=measured)


main()
