"""scale.py [--crates N] SNEK...

Times `snek status` with nothing changed, for each of these binaries, on a checkout with N small crates that it makes up, 500
without an option. The internal Rust simulation writes synthetic data under distinct cache keys. It never proves anything."""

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


def make(root, count):
    """A checkout with this many crates, each on a few of those before it, with as many files as ours have."""
    numbers = random.Random(1)
    (root / "rattle/corpus").mkdir(parents=True)
    shutil.copy(REPO / "snek.toml", root / "snek.toml")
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
        (root / "cache/snek").mkdir(parents=True)
        shared = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
        (root / "cache/snek/rattle").symlink_to(shared / "snek/rattle")
        environment = os.environ | {
            "XDG_CACHE_HOME": str(root / "cache"),
            "CARGO_MANIFEST_DIR": str(root / "checkout"),
        }

        def run(snek, *words):
            start = time.monotonic()
            # __scale is available only in builds with the non-default
            # scale-stub feature. Its cache keys carry a scale marker and can
            # never be reused as proof receipts.
            done = subprocess.run([snek.resolve(), "__scale", *words, "--unsafe-rust-runner"], env=environment, capture_output=True, text=True)
            if done.returncode != 0:
                raise SystemExit(f"{snek} {' '.join(words)} failed: {done.stdout[-2000:]}{done.stderr[-2000:]}")
            return time.monotonic() - start, done.stdout

        # The last one is the newest, which starts the most steps at once.
        print(f"the first run of all steps took {run(asked.snek[-1], 'prove')[0]:.1f} s")
        store = root / "cache/snek"
        if (store / "unsafe-rust-runner").is_dir():
            store /= "unsafe-rust-runner"
        steps = len(list((store / "steps").iterdir()))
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
