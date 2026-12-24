#!/usr/bin/env python3
"""Has Rattle look at `cpython_bytes` with one mistake at a time, and checks that it refuses each for the right reason, on x86-64 Linux.

Each is what a rule of CPython's forbids. Rattle's compiler finds all but the last, which only a proof can. That one is tried and not
proven, so it takes no longer. The crate without a mistake passes the same way, or nothing here would say much."""

import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

LIMIT = 120
ROOT = pathlib.Path(__file__).resolve().parents[2]
GIVE = "            Py_DecRef(python, object);\n"
LOOK = "            let length = length_or(python, object.as_object(), 0);\n"
CLEAR = "            PyErr_Clear(python, raised);\n            true\n"

# A mistake, the text that it changes, what comes in its place, and what Rattle then says.
LOST = "a value that can't be dropped is lost here"
MISTAKES = {
    "leaked": (GIVE, "", LOST),
    "given_twice": (GIVE, GIVE + GIVE, "this value may have been moved"),
    "used_after": (LOOK + GIVE, GIVE + LOOK, "this value may have been moved"),
    "borrowed_after": (
        LOOK + GIVE,
        "            let borrowed = object.as_object();\n" + GIVE + LOOK.replace("object.as_object()", "borrowed"),
        "this is moved while it is borrowed",
    ),
    "without_gil": (GIVE, GIVE.replace("python, ", ""), "this call takes 2 arguments, but has 1"),
    "on_a_thread": (
        GIVE,
        "            std::thread::spawn(move || Py_DecRef(python, object)).join();\n",
        "this closure captures `python`, but `Python` doesn't implement `Send`",
    ),
    "failure_ignored": (GIVE, GIVE + "            PyBytes_FromStringAndSize(python, bytes);\n", LOST),
    "length_unchecked": (GIVE, "            PyBytes_Size(python, object.as_object());\n" + GIVE, LOST),
    "exception_forgotten": ("Err(raised) => {\n" + CLEAR, "Err(_) => {\n            true\n", LOST),
    "wrong_contents": ("to_le_bytes", "to_be_bytes", "`measured` has goals that its tactic doesn't prove"),
}


def main():
    (ROOT / ".tmp").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="bugs.", dir=ROOT / ".tmp") as work:
        return check(pathlib.Path(work))


def check(work):
    """In a checkout of its own, with a crate for each mistake."""
    for it in ("flake.nix", "flake.lock", "rust-toolchain.toml", "snek.toml"):
        shutil.copy(ROOT / it, work)
    (work / "rattle").mkdir()
    for it in ("sandbox.sh", "print.sh", "interpret.sh", "steps.py", "cases.py", "mirtext", "interpret", "cpython_raw"):
        source, target = ROOT / "rattle" / it, work / "rattle" / it
        shutil.copytree(source, target) if source.is_dir() else shutil.copy(source, target)
    # Nix takes a flake only from files that Git knows.
    subprocess.run(["git", "init", "-q", work], check=True)
    subprocess.run(["git", "-C", work, "add", "."], check=True)

    own = ROOT / "rattle/cpython_bytes"
    right = (own / "src/lib.rt").read_text()
    if "unsafe" in right:
        sys.exit("with `unsafe`, `cpython_bytes` can forge what the types stand for")
    for name, (old, new, _) in {"nothing_wrong": ("", "", ""), **MISTAKES}.items():
        if old and right.count(old) != 1:
            sys.exit(f"{name} changes {right.count(old)} places")
        crate = work / "rattle" / name
        shutil.copytree(own, crate)
        (crate / "src/lib.rt").write_text(right.replace(old, new) if old else right)
    subprocess.run(["cargo", "build", "-q", "-p", "snek"], cwd=ROOT, check=True)
    snek = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"), "debug/snek").resolve()
    # The scripts call it by this name.
    shim = work / "rattle/snek.sh"
    shim.write_text(f'#!/usr/bin/env bash\nexec "{snek}" "$@"\n')
    shim.chmod(0o755)
    command = [snek, "check", "nothing_wrong", *MISTAKES]
    try:
        run = subprocess.run(command, env=os.environ | {"CARGO_MANIFEST_DIR": str(work)}, capture_output=True, text=True, timeout=LIMIT)
    except subprocess.TimeoutExpired:
        return f"Rattle took longer than {LIMIT} s"
    said = run.stdout + run.stderr
    unseen = [] if "rattle/nothing_wrong: trial passed" in said else ["nothing_wrong, which has to pass"]
    for name, (_, _, reason) in MISTAKES.items():
        errors = [it for it in said.splitlines() if it.startswith(f"error: rattle/{name}/")]
        if any(reason in it for it in errors):
            print(f"refused: {name}")
        else:
            unseen.append(name)
    if unseen:
        return f"{said}\nRattle didn't refuse these, or for another reason: {', '.join(unseen)}"


if __name__ == "__main__":
    sys.exit(main())
