"""Calls the proven function from Python. `test.sh` puts the module on the path."""

import pathlib
import sys

import rattle2_spike

cases, answers = (pathlib.Path(name).read_text().splitlines() for name in sys.argv[1:])
assert cases and len(cases) == len(answers)
for case, answer in zip(cases, answers):
    assert rattle2_spike.sum(bytes.fromhex(case)) == int(answer), case

print("sum(b'rattle') =", rattle2_spike.sum(b"rattle"))
