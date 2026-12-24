"""bench.py ROUNDS WORKERS PROVEN RUST LOAD

Counts the instructions and the CPU time of two relays for each frame that they deliver: `rattle/native_relay` as Rattle
compiled it, and the same shard as `mir2rs` translated it, behind a loop in Rust. `load` has 2,000 viewers of one track and
sends each a frame of 300 bytes every 100 ms, as moq's `chat` does. The relay has cores of its own.
"""

import os
import signal
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

VIEWERS = 2000
BYTES = 300
SECONDS = 2
# A new connection costs up to 7,000 instructions more for each frame, probably as Linux acknowledges its first segments at
# once. By now the count is steady.
WARM = 2.5
CORES = os.environ.get("BENCH_RELAY_CPUS", "4-7")
LOAD_CORES = os.environ.get("BENCH_GENERATOR_CPUS", "0-3")
# A processor with two kinds of cores has a counter for each, and both ranges have to be of the first kind.
KIND = "cpu_core" if Path("/sys/devices/cpu_core").exists() else "cpu"
EVENTS = [f"{KIND}/instructions/", f"{KIND}/instructions/u", "task-clock"]


def pinned(cores: str, *command: str | int, **options) -> subprocess.Popen:
    words = ["taskset", "-c", cores, *map(str, command)]
    return subprocess.Popen(words, text=True, bufsize=1, stdout=subprocess.PIPE, **options)


def run(relay: str, workers: int, load: str, work: Path) -> tuple[list[float], float]:
    """What each frame cost by each event, and how many frames came in a second."""
    server = pinned(CORES, relay, 0, workers)
    client = perf = None
    try:
        port = server.stdout.readline().split(":")[2].split()[0]
        client = pinned(LOAD_CORES, load, port, VIEWERS, BYTES, stdin=subprocess.PIPE)

        def frames() -> int:
            # `load` answers when each viewer has the newest frame, so the relay has nothing to do.
            print(file=client.stdin, flush=True)
            return int(client.stdout.readline())

        assert client.stdout.readline() == "ready\n", "the load failed"
        time.sleep(WARM)
        for name in ("control", "answers", "counts"):
            (work / name).unlink(missing_ok=True)
        os.mkfifo(work / "control")
        os.mkfifo(work / "answers")
        fifos = f"fifo:{work}/control,{work}/answers"
        perf = subprocess.Popen(
            ["perf", "stat", "-x,", "-D-1", "-o", work / "counts", "-e", ",".join(EVENTS), "-p", str(server.pid)]
            + ["--control", fifos]
        )
        with open(work / "control", "w") as control, open(work / "answers") as answers:

            def tell(word: str) -> None:
                print(word, file=control, flush=True)
                assert "ack" in answers.readline(), "perf failed"

            before, start = frames(), time.monotonic()
            tell("enable")
            time.sleep(SECONDS)
            count, took = frames() - before, time.monotonic() - start
            tell("disable")
        # It writes the counts when it is interrupted.
        perf.send_signal(signal.SIGINT)
        perf.wait(timeout=10)
        lines = [line.split(",") for line in (work / "counts").read_text().splitlines() if line.count(",") > 3]
        assert len(lines) == len(EVENTS), lines
        assert all(float(line[4]) > 99 for line in lines), f"a counter was shared: {lines}"
        return [float(line[0]) / count for line in lines], count / took
    finally:
        for it in (perf, client, server):
            if it:
                it.kill()
                it.wait()


def main() -> None:
    rounds, workers, proven, rust, load = sys.argv[1:]
    relays = {"Rattle -O3": proven, "mir2rs and rustc": rust}
    cells = {}
    with tempfile.TemporaryDirectory() as work:
        for round in range(int(rounds)):
            for count in map(int, workers.split(",")):
                # Neither always goes first.
                for name in sorted(relays, reverse=round % 2 == 1):
                    cells.setdefault((count, name), []).append(run(relays[name], count, load, Path(work)))
    print("workers relay              instructions/frame [range]      in the program   CPU us/frame [range]     frames/s")
    for (count, name), runs in sorted(cells.items()):
        all, user, clock = zip(*(costs for costs, _ in runs))
        # `task-clock` is in milliseconds.
        clock = [it * 1000 for it in clock]
        print(
            f"{count:7} {name:18} {statistics.median(all):8,.0f} [{min(all):,.0f} to {max(all):,.0f}]"
            f"  {statistics.median(user):8,.0f} [{min(user):,.0f} to {max(user):,.0f}]"
            f"  {statistics.median(clock):6.2f} [{min(clock):.2f} to {max(clock):.2f}]"
            f"  {min(rate for _, rate in runs):8,.0f}"
        )


main()
