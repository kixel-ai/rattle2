"""round.py logic | library | controls

Runs in the sandbox, with a compiler and its logic at /stdlib.

  logic     checks the logic of this checkout into /stdlib
  library   compiles and proves the standard library of this checkout into /stdlib/crates, as far as it can
  controls  proves the crates in controls/ with the `core` that is there, each by itself
"""

import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, "/ours")
from steps import STDLIB, STEPS, Crate, check_logic, prove, standard_library  # noqa: E402


def attempt(what, run):
    """A step that fails has printed why, and exits."""
    try:
        run()
        print(f"{what}: accepted", flush=True)
        return True
    except SystemExit:
        print(f"{what}: refused", flush=True)
        return False


def library(pool):
    (STDLIB / "crates").mkdir()
    theorems = {}

    def start(crate):
        theorems[crate.name] = prove(crate, pool)

    for crate in standard_library(Path("library")).values():
        # Those after it need its contracts.
        if not attempt(f"contracts of {crate.name}", lambda: start(crate)):
            break
    for name, theorem in theorems.items():
        attempt(f"theorem of {name}", theorem.result)


def controls(pool):
    core = standard_library(Path("library"))["core"]
    for source in sorted(Path("/ours/stdlib32/controls").iterdir()):
        crate = Crate(source.name, source, Path("/tmp") / source.name, [core], const_eval=True)
        attempt(f"control {source.name}", lambda: prove(crate, pool).result())


with ThreadPoolExecutor(STEPS) as pool:
    match sys.argv[1:]:
        case ["logic"]:
            check_logic()
        case ["library"]:
            library(pool)
        case ["controls"]:
            controls(pool)
        case _:
            sys.exit(__doc__)
