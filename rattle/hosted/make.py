"""make.py

Runs in the sandbox, and compiles /ours/hosted into /proofs/hosted_mir. It is `rattle/mirtext` but for its `main`, and has the
compiler's own reader of what a crate says of its foreign functions. `rattle/steps.py` can't make it, as an edit there or in
`rattle/mirtext` would print the MIR of all proven crates again.
"""

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/ours")
import steps

USES = ["compiler/backend/abi/ffi/foreign", "compiler/backend/bodies:mir_library", "compiler/backend/codegen"]
USES += ["compiler/backend/object", "compiler/base", "compiler/encoding", "compiler/limits", "compiler/mir"]
USES += ["compiler/cli", "compiler/cli/header:file_header", "compiler/backend/link/versions:link_versions"]
# Shared readers and writers of whole-program MIR.
SHARED = ["file", "json", "names", "print"]


def sources():
    source = Path("/tmp/hosted/src")
    shutil.copytree("/ours/hosted/src", source)
    for name in SHARED:
        shutil.copyfile(f"/ours/mirtext/src/{name}.rt", source / f"{name}.rt")
    return source / "main.rt"


def main():
    steps.make_on_compiler("hosted_mir", sources(), USES)


if __name__ == "__main__":
    main()
