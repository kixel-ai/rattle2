"""run.py JOBS

Runs in the sandbox, since these programs are code we don't trust, with `snek` at /mir2rs and runtime support at /mir2rs-rt. Each line on
stdin is a program's name, crate and MIR as JSON. Translates and compiles each, and runs it with no input, arguments or
variables. Prints a line of JSON for each, with how it ended and what it wrote, or else which `step` failed, its `status` and its `error`.
"""

import base64
import json
import os
import subprocess
import sys
import tempfile
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

# How long each step may take.
SECONDS = {"mir2rs": 30, "rustc": 120, "run": 120}
RUSTC = ["rustc", "--edition", "2024", "-Awarnings", "-Cdebug-assertions=on", "-Cstrip=symbols"]
MAIN = "mod mir; mod rt; mod simd; fn main() -> std::process::ExitCode { unsafe { mir::main() }.into() }"
# rustc's debug build takes many times the stack that Rattle's own code does.
LIMITS = ["/usr/bin/prlimit", "--core=0", f"--stack={1 << 30}:"]


def coded(data):
    return base64.b64encode(zlib.compress(data, 1)).decode()


class Failed(Exception):
    def __init__(self, step, status, error):
        self.found = {"step": step, "status": status, "error": error}


def step(name, command, **options):
    try:
        done = subprocess.run(command, capture_output=True, timeout=SECONDS[name], **options)
    except subprocess.TimeoutExpired:
        raise Failed(name, None, f"takes more than {SECONDS[name]} s") from None
    if name != "run" and done.returncode != 0:
        raise Failed(name, done.returncode, done.stderr.decode(errors="replace"))
    return done


def outcome(program):
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        mir = zlib.decompress(base64.b64decode(program["mir"]))
        done = step("mir2rs", ["/mir2rs/snek", "rs", "emit", "--entries", f"{program['crate']}::main"], input=mir)
        (folder / "mir.rs").write_bytes(done.stdout)
        for file in ("rt.rs", "simd.rs"):
            (folder / file).write_bytes(Path("/mir2rs-rt/src", file).read_bytes())
        (folder / "main.rs").write_text(MAIN)
        step("rustc", [*RUSTC, "-o", folder / "program", folder / "main.rs"], env=os.environ | {"RUSTC_BOOTSTRAP": "1"})
        (folder / "empty").mkdir()
        done = step("run", [*LIMITS, folder / "program"], stdin=subprocess.DEVNULL, env={}, cwd=folder / "empty")
        return {"ended": done.returncode, "stdout": coded(done.stdout), "stderr": coded(done.stderr)}


def run(line):
    program = json.loads(line)
    try:
        found = outcome(program)
    except Failed as error:
        found = error.found
    return {"name": program["name"]} | found


def main():
    with ThreadPoolExecutor(int(sys.argv[1])) as pool:
        for done in pool.map(run, sys.stdin.buffer):
            print(json.dumps(done), flush=True)


main()
