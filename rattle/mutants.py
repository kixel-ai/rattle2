"""What the scripts share that plant bugs in copies of our crates."""

import functools
import io
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

RATTLE = Path(__file__).resolve().parent
# How many bugs are checked at once. Each may take several cores, and gigabytes.
JOBS = 4


def scratch():
    """A folder that is deleted after its `with`."""
    (RATTLE.parent / ".tmp").mkdir(exist_ok=True)
    return tempfile.TemporaryDirectory(dir=RATTLE.parent / ".tmp", prefix="mutants.")


def prove(folder, *words):
    """Whether `snek` proves these, or builds them with --unproved, and what Rattle prints. The program goes into this
    folder, so it replaces no other's."""
    done = subprocess.run([RATTLE / "snek.sh", "prove", "--raw", "--out", Path(folder) / "proofs", *words], capture_output=True, text=True)
    # Then it can't tell, which is no refusal.
    if done.returncode not in (0, 1) and "error: " not in done.stdout:
        sys.exit(f"snek failed:\n{done.stdout}{done.stderr}")
    return done.returncode == 0, done.stdout + done.stderr


def build(folder, *crates):
    """Compiles a program without proofs."""
    is_built, printed = prove(folder, "--unproved", *crates)
    if not is_built:
        sys.exit(f"it doesn't compile:\n{printed}")


def sandbox(folder, *command):
    """The command that runs this one in the sandbox, with what `prove` wrote into this folder at /proofs."""
    return [RATTLE / "sandbox.sh", "--offline", "--proofs-in", Path(folder) / "proofs", *command]


def prove_below(crates):
    """Proves crates without bugs once, for all jobs."""
    if crates:
        subprocess.run([RATTLE / "snek.sh", "prove", *crates], check=True)


def check_all(check, jobs, below=()):
    """Calls `check(folder, say, *job)` for each job, some at once, which returns what is wrong. Each has a folder of its own,
    and prints with `say`. Fails if anything is wrong with any."""
    prove_below(below)

    def run(folder, job):
        said = io.StringIO()
        folder.mkdir()
        return list(check(folder, functools.partial(print, file=said), *job)), said.getvalue()

    failures = []
    with scratch() as root, ThreadPoolExecutor(JOBS) as pool:
        for found, said in pool.map(run, [Path(root) / str(at) for at in range(len(jobs))], jobs):
            print(said, end="", flush=True)
            failures += found
    if failures:
        sys.exit("\n".join(failures))
