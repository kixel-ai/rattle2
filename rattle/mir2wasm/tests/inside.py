"""inside.py COMPILER

Runs in the sandbox. Each line on stdin is a program as JSON, and so is what the compiler makes of it, on stdout: the
module or the message, and the seconds that the fastest of its runs took."""

import json
import subprocess
import sys
import time

for line in sys.stdin:
    program = json.loads(line)
    command = [sys.argv[1], *program["exports"]]
    fastest = None
    for _ in range(program["runs"]):
        start = time.perf_counter()
        done = subprocess.run(command, input=bytes.fromhex(program["mir"]), capture_output=True)
        took = time.perf_counter() - start
        fastest = took if fastest is None else min(took, fastest)
    # It ends with 0 or 1. Anything else is a panic, a signal or a bug of ours.
    answer = {"status": done.returncode, "module": done.stdout.hex(), "message": done.stderr.decode(), "seconds": fastest}
    print(json.dumps(answer))
