"""interpret.py CRATE...

Runs in the sandbox. Compiles these crates of ours, each after those that it uses and a program last, with no proof, and has Rattle's
interpreter run the program. That stops at an index, an overflow or a use of memory that is wrong, where an unproved build goes on.
"""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, "/ours/corpus")
import answers  # noqa: E402

RATTLE = answers.RATTLE
OUT = Path("/tmp/ours")


def source_file(name, file):
    """Read a local crate or the pinned checkout of an external crate."""
    file = f"{file}.rt"
    local = Path("/ours") / name / "src" / file
    return local if local.exists() else Path("/external") / name / "src" / file


def main():
    crates = sys.argv[1:]
    OUT.mkdir()
    answers.OUT.mkdir()
    standard = [answers.target(f"//library/{it}:{it}") for it in answers.BUNDLED]
    seen = [word for it in standard for word in ("--interface", answers.file(it, "rti"), "--codegen-interface", answers.file(it, "rtc"))]
    jobs = []
    with ThreadPoolExecutor(8) as pool:
        for it in standard:
            jobs.append(pool.submit(answers.build, it))
        for name in crates:
            is_last = name == crates[-1]
            sources = [*seen, source_file(name, 'main' if is_last else 'lib').as_posix()]
            if not is_last:
                interface = ["--interface", OUT / f"{name}.rti", "--codegen-interface", OUT / f"{name}.rtc"]
                answers.run(RATTLE, "interface", "--crate-name", name, "--output", interface[1], "--codegen-output", interface[3], *sources)
                seen += interface
            jobs.append(pool.submit(answers.run, RATTLE, "mir", "--unproved", "--crate-name", name, "--output", OUT / f"{name}.mir", *sources))
        for it in jobs:
            it.result()
    files = [answers.file(it, "mir") for it in standard] + [OUT / f"{it}.mir" for it in crates]
    ended = OUT / "ended"
    steps = ["--max-interpreted-steps", str(answers.STEPS)]
    done = subprocess.run([RATTLE, "interpret", "--crate-name", crates[-1], "--output", ended, *steps, *files], stdin=subprocess.DEVNULL)
    if done.returncode != 0:
        sys.exit("the interpreter failed")
    if not (how := ended.read_text().strip()).startswith("returned"):
        sys.exit(f"it ended with: {how}")


if __name__ == "__main__":
    main()
