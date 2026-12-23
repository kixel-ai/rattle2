"""run.py JOBS

Runs in the sandbox, since these programs come from Rattle's repository. Runs each file of the tar on stdin with no input,
arguments or variables, and prints a line of JSON for each, with how it ended and what it wrote.
"""

import base64
import json
import resource
import subprocess
import sys
import tarfile
import tempfile
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

SECONDS = 120


def coded(data):
    return base64.b64encode(zlib.compress(data, 1)).decode()


def run(path):
    with tempfile.TemporaryDirectory() as folder:
        try:
            done = subprocess.run([path], capture_output=True, stdin=subprocess.DEVNULL, env={}, cwd=folder, timeout=SECONDS)
        except subprocess.TimeoutExpired:
            return {"name": path.name, "ended": f"takes more than {SECONDS} s"}
    path.unlink()
    return {"name": path.name, "ended": done.returncode, "stdout": coded(done.stdout), "stderr": coded(done.stderr)}


def main():
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    # rustc's debug build takes many times the stack that Rattle's own code does.
    hard = resource.getrlimit(resource.RLIMIT_STACK)[1]
    size = 1 << 30
    resource.setrlimit(resource.RLIMIT_STACK, (size if hard == resource.RLIM_INFINITY else min(size, hard), hard))
    with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(int(sys.argv[1])) as pool:
        with tarfile.open(fileobj=sys.stdin.buffer, mode="r|") as archive:
            archive.extractall(folder, filter="data")
        for done in pool.map(run, sorted(Path(folder).iterdir())):
            print(json.dumps(done), flush=True)


main()
