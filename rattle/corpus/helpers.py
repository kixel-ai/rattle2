"""Stage native helpers in the sandbox. Rattle's proofs cover none of these tools."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "/ours")
import steps


def check_native(path):
    """As in snek's matches_executable, require little-endian ELF64 for this host."""
    host = os.uname().machine
    machines = {62: "x86_64", 183: "aarch64"}
    with path.open("rb") as binary:
        header = binary.read(64)
    if len(header) != 64 or not header.startswith(b"\x7fELF\x02\x01"):
        sys.exit(f"error: {path} is not a little-endian ELF64 executable for {host}")
    machine = int.from_bytes(header[18:20], "little")
    if machines.get(machine) != host:
        sys.exit(f"error: {path} has ELF machine {machines.get(machine, machine)}, expected {host}")


def package_random():
    """Join the unproved generator with the bundle's library bodies and print its hosted input."""
    library = steps.standard_library(Path("library"))
    source = []
    for name in ("core", "access", "std"):
        source += ["--interface", library[name].file("rti"), "--codegen-interface", library[name].file("rtc")]
    steps.rattle("mir", "/tmp/random.mir", "--crate-name", "random_program", *source, "tests/random/src/main.rt")
    bodies = [it.file("rtb") for it in library.values()]
    subprocess.run(["/proofs/join", "/tmp/whole", "random_program", *bodies, "/tmp/random.mir"], check=True)
    subprocess.run(["/proofs/mirtext", "program", "/tmp/whole", "random_program::main", "os::thread_local::destroy_all"], check=True)


def main():
    mode = sys.argv[1]
    # What it stages, and the steps that make them on x86-64.
    modes = {
        "mirtext": (["mirtext"], ["mirtext"]),
        "corpus": (["mirtext", "join"], ["mirtext", "corpus"]),
        "random": (["mirtext", "join"], ["mirtext", "corpus"]),
        "fuzz": (["mirtext", "join", "interpret"], ["mirtext", "corpus", "interpret"]),
    }
    if mode not in modes:
        sys.exit("usage: helpers.py mirtext | corpus | random | fuzz")
    names, made = modes[mode]
    if os.uname().machine == "x86_64":
        for step in made:
            subprocess.run([sys.executable, "-I", "/ours/steps.py", step], check=True)
        for name in names:
            check_native(steps.PROOFS / name)
        return

    # rattle/helpers.sh supplies the checkout's hashes, including steps.py in each.
    hashes = {name: digest for digest, name in map(str.split, sys.stdin)}
    manifest = steps.STDLIB / "helpers.sha256"
    entries = manifest.read_text().splitlines() if manifest.is_file() else []
    for name in names:
        found = [line for line in entries if line.endswith(f" {name}")]
        if name not in hashes or found != [f"{hashes[name]} {name}"]:
            sys.exit(f"error: {manifest} does not match the current sources of {name}")
        check_native(steps.STDLIB / name)
    for name in names:
        steps.remove(name)
        shutil.copy(steps.STDLIB / name, steps.PROOFS / name)
    if mode == "random":
        package_random()


if __name__ == "__main__":
    main()
