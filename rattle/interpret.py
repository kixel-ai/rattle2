"""interpret.py CRATE...

Runs in the sandbox. Compiles the crates at /crates with no proof, each of which can use those before it, runs the last
one's main in Rattle's interpreter, and prints how that ended. The interpreter checks each index and overflow."""

import subprocess
import sys
from pathlib import Path

RATTLE = "/stdlib/rattle"
LIBRARY = {"core": "", "os": "core", "access": "core os", "heap": "core access os", "global": "core", "alloc": "core global",
           "std": "core access alloc global heap os"}
# Enough for what `moq_wire/bugs.py` runs. A bug that never ends takes them all, which is a few seconds.
STEPS = 300_000_000
OUT = Path("/tmp/out")


def interpret(crates):
    OUT.mkdir()
    jobs, mir = [], []

    def start(step, name, output, *words):
        jobs.append(subprocess.Popen([RATTLE, step, "--crate-name", name, "--output", output, *words]))

    def finish():
        if any([it.wait() for it in jobs]):
            sys.exit("error: a crate doesn't compile")
        jobs.clear()

    def words(below):
        for name in below:
            folder = Path("/stdlib/crates") if name in LIBRARY else OUT
            yield from ["--interface", folder / f"{name}.rti", "--codegen-interface", folder / f"{name}.rtc"]

    for name, below in LIBRARY.items():
        mir.append(OUT / f"{name}.mir")
        root = f"/rattle/rattle/library/{name}/src/lib.rt"
        start("mir", name, mir[-1], "--library-crates", ",".join(LIBRARY), *words(below.split()), root)
    known = ["core", "std"]
    for name in crates:
        root = Path("/crates") / name / "src/lib.rt"
        if name != crates[-1]:
            layouts = ["--codegen-output", OUT / f"{name}.rtc"]
            subprocess.run([RATTLE, "interface", "--crate-name", name, "--output", OUT / f"{name}.rti", *layouts, *words(known), root], check=True)
        else:
            root = root.with_name("main.rt")
        mir.append(OUT / f"{name}.mir")
        start("mir", name, mir[-1], *words(known), root)
        known.append(name)
    finish()
    ended = OUT / "ended"
    limit = ["--max-interpreted-steps", str(STEPS)]
    done = subprocess.run([RATTLE, "interpret", "--crate-name", crates[-1], "--output", ended, *limit, *mir])
    print(ended.read_text().strip() if ended.exists() else f"error: {done.returncode}")


interpret(sys.argv[1:])
