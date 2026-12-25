"""Prints the inputs of rattle/cases.py, and says which of its long ones `sum` needs."""

import runpy
from pathlib import Path

runpy.run_path(str(Path(__file__).resolve().parents[1] / "cases.py"))
# These totals just pass what 16 bits hold.
for count in (257, 258):
    print("sum", "ff" * count, "keep")
