#!/usr/bin/env python3
"""Compares what `mir2js` writes with the WebAssembly of `mir2rs` and with the handwritten JavaScript of `moq/js`: how fast a call
is in V8 and in Bun, and how large each is, minified and gzipped.

It takes about a minute. Each time is the range of a few runs of an engine, which each give the least of their samples.
`just js-bench` gets the pinned moq first."""

import gzip
import json
import os
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
OUT = REPO / ".tmp/js-bench"
WASM = REPO / ".tmp/mir2wasm-bench"
RUNS = 5
ENGINES = {"V8": ["node"], "Bun": ["bun", "run"]}
CRATES = ["varint", "comb", "spike", "boundary", "kuic_base"]


def run(*command, **options):
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True, **options).stdout


def bundle(source, name):
    path = OUT / f"{name}.js"
    run("bun", "build", "--minify", "--format=esm", "--target=browser", f"--outfile={path}", str(source))
    return path


def only(crate, *names):
    """A module with just these exports, of which a bundler leaves out the rest."""
    source = OUT / f"{crate}-some.ts"
    source.write_text(f'export {{ {", ".join(names)} }} from "./{crate}/index.ts";\n')
    return bundle(source, f"{crate}-some")


def wasm(program, profile):
    """As `rattle/mir2wasm/bench` builds it."""
    manifest = REPO / "rattle/mir2wasm/bench/Cargo.toml"
    command = ["cargo", "build", "-q", "--manifest-path", str(manifest), "--target", "wasm32-wasip1", "--locked", "--profile", profile]
    run(*command, *(["--features", program] if program else []), env=os.environ | {"CARGO_TARGET_DIR": str(WASM)})
    path = OUT / f"{program}-{profile}.wasm"
    path.write_bytes((WASM / "wasm32-wasip1" / profile / "bench.wasm").read_bytes())
    return path


def size(path):
    data = path.read_bytes()
    return f"{len(data):7} bytes, {len(gzip.compress(data, 9)):6} gzipped"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for crate in CRATES:
        run(str(REPO / "rattle/snek.sh"), "js", crate, "--out", str(OUT / crate))
    ours = {it: bundle(OUT / it / "index.ts", it) for it in CRATES}
    moq = bundle(HERE / "moq.ts", "moq")
    modules = {it: {"mir2js": ours[it], "wasm": wasm(it, "release")} for it in ("varint", "comb")}
    modules["varint"]["moq"] = moq

    print("size, minified")
    for crate in CRATES:
        print(f"  {crate:10} mir2js           {size(ours[crate])}")
    some = only("varint", "value", "rest", "size")
    print(f"  {'varint':10} mir2js, 3 of 4   {size(some)}")
    print(f"  {'varint':10} moq/js, those 3  {size(moq)}")
    for program in ("varint", "comb"):
        print(f"  {program:10} wasm, for size   {size(wasm(program, 'small'))}")
        print(f"  {program:10} wasm, for speed  {size(modules[program]['wasm'])}")
    print(f"  {'nothing':10} wasm, for size   {size(wasm(None, 'small'))}")

    print("load average", *os.getloadavg())
    for engine, command in ENGINES.items():
        print(f"nanoseconds in {engine}")
        for program, paths in modules.items():
            words = [f"{kind}={path}" for kind, path in paths.items()]
            runs = [json.loads(run(*command, str(HERE / "bench.mjs"), program, *words)) for _ in range(RUNS)]
            for name, kinds in runs[0].items():
                for kind in kinds:
                    times = [it[name][kind] for it in runs]
                    print(f"  {program:7} {name:16} {kind:7} {min(times):9.1f} to {max(times):9.1f}")
    print("load average", *os.getloadavg())


if __name__ == "__main__":
    main()
