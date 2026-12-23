#!/usr/bin/env python3
"""Compares `mir2wasm` with `mir2rs`, `rustc` and LLVM for wasm32-wasip1, on `comb` and `varint`: how long each takes to
compile a program, how many bytes that gives, and how fast V8 runs it. Rattle proved `spike` for 64 bits only, so `mir2rs`
refuses it here. `just mir2wasm` has to have built the compiler."""

import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "tests"))
sys.dont_write_bytecode = True

from compiler import compile_programs  # noqa: E402
from programs import PROGRAMS, RATTLE  # noqa: E402

TARGET = RATTLE.parent / ".tmp/mir2wasm-bench"
RUNS = 3


def cargo(program, profile):
    command = ["cargo", "build", "-q", "--manifest-path", HERE / "Cargo.toml", "--target", "wasm32-wasip1", "--locked"]
    command += ["--profile", profile, *(["--features", program] if program else [])]
    # No cache, so that this times the compiler. What isn't ours stays built.
    cached = ("RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER")
    env = {name: it for name, it in os.environ.items() if name not in cached}
    # Not through the shim of `mbx`, which would put its cache back.
    env["PATH"] = ":".join(it for it in env["PATH"].split(":") if "/mbx/" not in it)
    subprocess.run(command, env=env | {"CARGO_TARGET_DIR": str(TARGET)}, check=True)
    return TARGET / "wasm32-wasip1" / profile / "bench.wasm"


def rust(program, profile):
    """Its module, and how long it takes to write the Rust and compile it, with `mir2rs` built."""
    cargo(program, profile)
    seconds = []
    for _ in range(RUNS):
        for package in (program, "bench"):
            command = ["cargo", "clean", "-q", "--manifest-path", HERE / "Cargo.toml", "--target", "wasm32-wasip1"]
            subprocess.run([*command, "--profile", profile, "-p", package], env=os.environ | {"CARGO_TARGET_DIR": str(TARGET)}, check=True)
        start = time.perf_counter()
        module = cargo(program, profile)
        seconds.append(time.perf_counter() - start)
    copy = TARGET / f"{program}-{profile}.wasm"
    shutil.copy(module, copy)
    return copy, min(seconds)


def main():
    print("load average", *os.getloadavg())
    ours = dict(zip([it.name for it in PROGRAMS], compile_programs(PROGRAMS, runs=20)))
    for profile in ("release", "small"):
        print(f"nothing at all, from rustc, {profile}: {cargo(None, profile).stat().st_size} bytes")
    for program in PROGRAMS:
        it = ours[program.name]
        assert it.module == program.module.read_bytes(), "run `just mir2wasm` first"
        print(f"\n{program.name}\n  mir2wasm        {it.seconds * 1e3:8.1f} ms {len(it.module):7} bytes")
        if program.name == "spike":
            continue
        paths = [program.module]
        for profile in ("release", "small"):
            path, seconds = rust(program.name, profile)
            paths.append(path)
            print(f"  mir2rs, {profile:7} {seconds * 1e3:8.1f} ms {path.stat().st_size:7} bytes")
        done = subprocess.run(["node", HERE / "run.mjs", program.name, *paths], stdout=subprocess.PIPE, text=True, check=True)
        for name, (mine, fast, small) in json.loads(done.stdout).items():
            print(f"  {name:16} mir2wasm {mine:8.1f} ns   release {fast:8.1f} ns ({mine / fast:.2f}x)   small {small:8.1f} ns ({mine / small:.2f}x)")


if __name__ == "__main__":
    main()
