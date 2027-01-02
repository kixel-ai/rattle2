"""Stage native helpers in the sandbox. Rattle's proofs cover none of these tools."""

import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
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


# What `operators` uses of Rattle's own crates.
INTERPRETER = ["compiler/base", "compiler/interpreter", "compiler/limits", "compiler/mir"]
OPERATORS = Path("/ours/corpus/operators/src/main.rt")


def package(name, files):
    """Join the bodies of an unproved program and print its hosted input."""
    whole = f"/tmp/{name}.whole"
    subprocess.run([steps.PROOFS / "join", whole, name, *files], check=True)
    subprocess.run([steps.PROOFS / "mirtext", "program", whole, f"{name}::main", "os::thread_local::destroy_all"], check=True)


def package_operators():
    """The bundle has the library alone, so this compiles the few crates of the compiler that its interpreter needs."""
    library = steps.standard_library(Path("library"))
    script = """
        source bootstrap/steps.sh
        for label; do crates "$label"; done | awk '!seen[$0]++' | while read -r crate; do
            echo "$(name "$crate") $(root "$crate")" $(for dep in $(dependencies "$crate"); do name "$dep"; done)
        done"""
    command = ["bash", "-euo", "pipefail", "-c", script, "bash", *INTERPRETER]
    listed = subprocess.run(command, check=True, capture_output=True, text=True).stdout
    crates = {name: (root, deps) for name, root, *deps in map(str.split, listed.splitlines()) if name not in library}
    work = Path("/tmp/operators")
    work.mkdir()

    def compiled(step, name, root, deps):
        words = ["--crate-name", name, "--library-crates", ",".join(library)]
        for dep in deps:
            own = library.get(dep)
            words += ["--interface", own.file("rti") if own else work / f"{dep}.interface"]
            words += ["--codegen-interface", own.file("rtc") if own else work / f"{dep}.codegen-interface"]
        output = work / f"{name}.{step}"
        steps.rattle(step, output, *words, root)
        return output

    with ThreadPoolExecutor(steps.STEPS) as pool:
        bodies = []
        for name, (root, deps) in crates.items():
            # Those above read these two. Nothing waits for a body.
            interfaces = [pool.submit(compiled, step, name, root, deps) for step in ("interface", "codegen-interface")]
            bodies.append(pool.submit(compiled, "mir", name, root, deps))
            for it in interfaces:
                it.result()
        uses = ["core", "std", *(Path(it).name for it in INTERPRETER)]
        bodies.append(pool.submit(compiled, "mir", "operators", OPERATORS, uses))
        files = [it.result() for it in bodies]
    package("operators", [*(it.file("rtb") for it in library.values()), *files])


def package_random():
    """The generator is in the pinned source, and uses only the library."""
    library = steps.standard_library(Path("library"))
    source = []
    for name in ("core", "access", "std"):
        source += ["--interface", library[name].file("rti"), "--codegen-interface", library[name].file("rtc")]
    steps.rattle("mir", "/tmp/random.mir", "--crate-name", "random_program", *source, "tests/random/src/main.rt")
    package("random_program", [*(it.file("rtb") for it in library.values()), "/tmp/random.mir"])


def main():
    mode = sys.argv[1]
    # What it stages, and the steps that make them on x86-64.
    modes = {
        "mirtext": (["mirtext"], ["mirtext"]),
        "corpus": (["mirtext", "join"], ["mirtext", "corpus"]),
        "random": (["mirtext", "join"], ["mirtext", "corpus"]),
        "fuzz": (["mirtext", "join", "interpret"], ["mirtext", "corpus", "interpret"]),
        "operators": (["mirtext", "join"], []),
    }
    if mode not in modes:
        sys.exit("usage: helpers.py mirtext | corpus | random | fuzz | operators")
    names, made = modes[mode]
    if os.uname().machine == "x86_64":
        for step in made:
            subprocess.run([sys.executable, "-I", "/ours/steps.py", step], check=True)
        if mode == "operators":
            names = ["operators"]
            make = lambda: steps.make_on_compiler("operators", OPERATORS, INTERPRETER)
            steps.once("operators", steps.key_of([OPERATORS]), make)
        for name in names:
            check_native(steps.PROOFS / name)
        return

    # rattle/helpers.sh supplies the checkout's hashes, including steps.py in each.
    hashes = {name: digest for digest, name in map(str.split, sys.stdin)}
    manifest = steps.STDLIB / "helpers.sha256"
    entries = manifest.read_text().splitlines() if manifest.is_file() else []
    # snek staged these from this checkout's exact source hashes.
    sources = {"mirtext": Path("/mirtext"), "interpret": Path("/interpret")}
    for name in names:
        if name in sources:
            check_native(sources[name])
            continue
        found = [line for line in entries if line.endswith(f" {name}")]
        if name not in hashes or found != [f"{hashes[name]} {name}"]:
            sys.exit(f"error: {manifest} does not match the current sources of {name}")
        sources[name] = steps.STDLIB / name
        check_native(sources[name])
    for name in names:
        steps.remove(name)
        shutil.copy(sources[name], steps.PROOFS / name)
    if mode == "random":
        package_random()
    elif mode == "operators":
        package_operators()


if __name__ == "__main__":
    main()
