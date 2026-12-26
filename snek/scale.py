"""scale.py [--crates N] SNEK...

Times `snek status` with nothing changed, for each of these binaries, on a checkout with N small crates that it makes up, 500
without an option. A stand-in for `bwrap` writes what each step would, so the cache is as large as if they were proven, and Rattle
never runs. Nothing here says that anything is proven. It needs the toolchain, and a host where `snek` takes `bwrap` from PATH."""

import argparse
import hashlib
import os
import random
import shutil
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
OURS = ["sandbox.sh", "print.sh", "interpret.sh", "steps.py", "cases.py", "mirtext", "interpret", "lines"]
# Answers as `step.sh` does, with bytes that no other step writes.
BWRAP = r"""#!/usr/bin/env bash
set -euo pipefail
key=$(printf '%s\n' "$@" | sed 's|^/.*/runs/[^/]*/||' | sha256sum | head -c 64)
while [ "$1" != -- ]; do shift; done
shift 5
count=$2
shift 2
echo "status 0"
for output in "${@:1:count}"; do
	echo "16384 $output"
	yes "$key $output" 2>/dev/null | head -c 16384
done || true
echo end
"""


def make(root, count):
    """A checkout with this many crates, each on a few of those before it, with as many files as ours have."""
    numbers = random.Random(1)
    (root / "rattle").mkdir(parents=True)
    for name in ["flake.nix", "flake.lock", "rust-toolchain.toml", "snek.toml"]:
        shutil.copy(REPO / name, root / name)
    for name in OURS:
        copy = shutil.copytree if (REPO / "rattle" / name).is_dir() else shutil.copy
        copy(REPO / "rattle" / name, root / "rattle" / name)
    script = root / "rattle/snek.sh"
    script.write_text('#!/usr/bin/env bash\nexec "$SNEK" "$@"\n')
    script.chmod(0o755)
    for at in range(count):
        crate = root / f"rattle/scale_{at}"
        deps = sorted({numbers.randrange(max(0, at - 60), at) for _ in range(numbers.randrange(3))}) if at else []
        for part, files, size in [("src", 5, 7000), ("specs", 3, 3300), ("proofs", 4, 6000)]:
            (crate / part).mkdir(parents=True)
            for file in range(files):
                name = "lib.rt" if (part, file) == ("src", 0) else f"f{file}.{'rt' if part == 'src' else 'antt'}"
                (crate / part / name).write_text(f"// {at} {part} {file}\n" + "let it = 1;\n" * (size // 12))
        (crate / "snek.toml").write_text(f"deps = {[f'scale_{it}' for it in deps]}\n".replace("'", '"'))
    subprocess.run("git init -q . && git add .", shell=True, cwd=root, check=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--crates", type=int, default=500)
    parser.add_argument("--runs", type=int, default=7)
    parser.add_argument("snek", type=Path, nargs="+")
    asked = parser.parse_args()
    (REPO / ".tmp").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=REPO / ".tmp") as root:
        root = Path(root)
        make(root / "checkout", asked.crates)
        for folder in ["cache", "bin"]:
            (root / folder).mkdir()
        shared = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
        (root / "cache/rattle2").symlink_to(shared / "rattle2")
        (root / "bin/bwrap").write_text(BWRAP)
        (root / "bin/bwrap").chmod(0o755)
        environment = os.environ | {
            "XDG_CACHE_HOME": str(root / "cache"),
            "CARGO_MANIFEST_DIR": str(root / "checkout"),
            "SNEK": str(asked.snek[-1].resolve()),
            "PATH": f"{root / 'bin'}:{os.environ['PATH']}",
        }

        def run(snek, *words):
            start = time.monotonic()
            done = subprocess.run([snek.resolve(), *words], env=environment, capture_output=True, text=True)
            if done.returncode != 0:
                raise SystemExit(f"{snek} {' '.join(words)} failed: {done.stdout[-2000:]}{done.stderr[-2000:]}")
            return time.monotonic() - start, done.stdout

        # The last one is the newest, which starts the most steps at once.
        print(f"the first run of all steps took {run(asked.snek[-1], 'prove')[0]:.1f} s")
        steps = len(list((root / "cache/snek/steps").iterdir()))
        print(f"{asked.crates} crates, {steps} steps in the cache")
        seen = set()
        for snek in asked.snek:
            for kept in [root / "cache/snek/seen", root / "checkout/.tmp/snek/seen"]:
                kept.unlink(missing_ok=True)
            first, said = run(snek, "status")
            times = [run(snek, "status")[0] for _ in range(asked.runs if first < 10 else 0)] or [first]
            seen.add(hashlib.sha256(said.encode()).hexdigest())
            print(f"{snek}: first {first:.2f} s, then a median of {statistics.median(times):.3f} s, {min(times):.3f} to {max(times):.3f}")
        if len(seen) != 1:
            raise SystemExit("they don't say the same")


if __name__ == "__main__":
    main()
