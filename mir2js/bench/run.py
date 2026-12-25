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
# What a page needs of the shared package to give a crate bytes and text, and to read what that gives.
SHARED = ["Vec_u8_from_js", "Vec_u8_as_slice", "Vec_u8_to_js", "RattleString_from_js", "RattleString_as_str", "RattleString_to_js"]


def run(*command, **options):
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True, **options).stdout


def write(crate):
    """Its package beside those of the others. Each comes with the same shared one."""
    run(str(REPO / "rattle/snek.sh"), "js", crate, "--out", str(OUT))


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
    # All go side by side, as a program that uses several has them.
    for crate in CRATES:
        write(crate)
    (OUT / "all.ts").write_text("".join(f'export * as {it} from "./{it}/index.ts";\n' for it in CRATES))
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
    print(f"  {'all 5':10} mir2js, one page {size(bundle(OUT / 'all.ts', 'all'))}")
    print(f"  {'js_std':10} mir2js, {len(SHARED)} calls  {size(only('js_std', *SHARED))}")
    print(f"  {'js_std':10} mir2js           {size(bundle(OUT / 'js_std/index.ts', 'js_std'))}")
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
