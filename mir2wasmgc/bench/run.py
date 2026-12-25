#!/usr/bin/env python3
"""Compares what `mir2wasmgc` writes with the TypeScript of `mir2js` and the WebAssembly of `mir2rs`: how large each is, gzipped and
with its glue, and how fast in Node, Bun and headless Chromium. It also says what a copy of bytes into a module costs.

It takes a minute or two once all is built, and leaves the numbers in `.tmp/gc-bench/found.json`. `just gc-bench` gets `wasm-opt`
first. It refuses to time anything that doesn't give what Rattle's interpreter gave, `wasm-opt`'s output too."""

import gzip
import json
import math
import os
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
OUT = REPO / ".tmp/gc-bench"
TESTS = REPO / "mir2js/tests/run"
ENGINES = {
    "Node": ["node", TESTS / "run.mjs"],
    "Bun": ["bun", TESTS / "run.mjs"],
    "Chromium": ["node", TESTS / "browser.mjs"],
}
# The functions that take bytes and give a number, of which the modules of all kinds here have just these.
CASES = {
    "varint": ["value", "rest", "size", "written"],
    "moq_auth": [f"{it}_cases" for it in "claims text grant wire lease".split()],
    "moq_wire": [
        f"{it}_cases"
        for it in "lite ietf message clock ledger paths times codes objects options ranges requests adverts sessions announces".split()
    ],
}
FEATURES = "gc reference-types simd bulk-memory multivalue nontrapping-float-to-int sign-ext mutable-globals".split()
# Those that `mir2js` and `mir2wasmgc` are timed as. V0 is as translated, V1 has no destructors that only free memory, and V2 went
# through `wasm-opt` too.
KINDS = {
    "gc V0": ("hybrid", "v0", None),
    "gc V1": ("hybrid", "v1", None),
    "gc V0 -Oz": ("hybrid", "v0", "-Oz"),
    "gc V0 -O3": ("hybrid", "v0", "-O3"),
    "gc V1 -Oz": ("hybrid", "v1", "-Oz"),
    "gc V1 -O3": ("hybrid", "v1", "-O3"),
    "pure V1 -O3": ("pure", "v1", "-O3"),
}
TIMED = ["gc V0", "gc V1", "gc V1 -Oz", "gc V1 -O3", "pure V1 -O3"]


def run(*command, **options):
    return subprocess.run([str(it) for it in command], check=True, stdout=subprocess.PIPE, text=True, **options).stdout


def optimize(source, level, path):
    run("wasm-opt", *(f"--enable-{it}" for it in FEATURES), level, source, "-o", path)
    return path


def paths(crate):
    """The exports that all kinds have, by their paths. A leaf of a crate isn't in its Rust."""
    return [f"only={crate}::{it}" for it in CASES.get(crate, [])]


def translate(crate, kind, is_whole=False):
    """A module, which has all of a crate's exports if `is_whole`. That of `comb` or of a map also says how to call it."""
    mode, version, level = KINDS[kind]
    path = OUT / f"{crate}-{'whole-' if is_whole else ''}{kind.replace(' ', '')}.wasm"
    flags = [mode, *(["opt"] if version == "v1" else []), *([] if is_whole else paths(crate))]
    if crate == "collections":
        text = (REPO / "rattle/collections/snek.toml").read_text()
        flags += [f"only={it}" for it in sorted(set(text.split('"'))) if it.startswith("collections::maps::")]
    if crate in ("comb", "collections") and not is_whole:
        flags.append("described")
    program = REPO / os.environ.get("CARGO_TARGET_DIR", "target") / "release/examples/translate"
    run(program, REPO / "rattle" / crate, path, *flags)
    if level is not None:
        optimize(path, level, path)
    return path


def typescript(crate):
    """Its package, and the one that all share, as one minified file for each choice of exports."""
    run(REPO / "rattle/snek.sh", "js", crate, "--out", OUT / crate)
    found = {}
    names = ", ".join(CASES.get(crate, []))
    for kind, text in {"some": f"{{ {names} }}" if names else "*", "whole": "*"}.items():
        source = OUT / crate / f"{kind}.ts"
        source.write_text(f'export {text} from "./{crate}/index.ts";\n')
        found[kind] = OUT / f"{crate}-{kind}.js"
        run("bun", "build", "--minify", "--format=esm", "--target=browser", f"--outfile={found[kind]}", source)
    return found


def rust(crate, profile):
    """The WebAssembly that rustc makes of `mir2rs`'s Rust, and what `wasm-opt` makes of that."""
    folder = HERE if crate.startswith("moq_") else REPO / "rattle/mir2wasm/bench"
    target = REPO / f".tmp/gc-bench-target/{crate}-{profile}"
    command = ["cargo", "build", "-q", "--manifest-path", folder / "Cargo.toml", "--target", "wasm32-wasip1", "--locked"]
    run(*command, "--profile", profile, "--features", crate, env=os.environ | {"CARGO_TARGET_DIR": str(target)})
    level = {"release": "-O3", "small": "-Oz"}[profile]
    path = OUT / f"{crate}-rust{level}.wasm"
    return optimize(target / "wasm32-wasip1" / profile / "bench.wasm", level, path)


def gzipped(*all):
    return sum(len(gzip.compress(it.read_bytes(), 9)) for it in all)


def mean(all):
    return math.exp(sum(map(math.log, all)) / len(all))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    run("cargo", "build", "-q", "--release", "-p", "mir2wasmgc", "--example", "translate", cwd=REPO)
    run("cargo", "build", "-q", "-p", "snek", cwd=REPO)
    glue = OUT / "glue.js"
    run("bun", "build", "--minify", "--format=esm", f"--outfile={glue}", HERE.parent / "glue.mjs")
    micro = OUT / "micro.wasm"
    run("wasm-as", *(f"--enable-{it}" for it in FEATURES), HERE / "micro.wat", "-o", micro)
    crates = ["varint", "comb", "moq_auth", "moq_wire"]
    with ThreadPoolExecutor(8) as pool:
        ours = {(crate, kind): pool.submit(translate, crate, kind) for crate in crates for kind in KINDS}
        ours |= {("collections", kind): pool.submit(translate, "collections", kind) for kind in TIMED}
        whole = {(crate, kind): pool.submit(translate, crate, kind, True) for crate in crates for kind in KINDS}
        scripts = {crate: pool.submit(typescript, crate) for crate in [*crates, "collections"]}
        natives = {(crate, it): pool.submit(rust, crate, it) for crate in crates for it in ("release", "small")}
        ours, whole, scripts, natives = ({key: it.result() for key, it in all.items()} for all in (ours, whole, scripts, natives))

    # With what puts bytes into a module. That of Rust needs the same, and TypeScript nothing.
    sizes = {}
    for crate in crates:
        own = sizes[crate] = {}
        own["mir2js"] = {"same exports": gzipped(scripts[crate]["some"]), "all": gzipped(scripts[crate]["whole"])}
        for profile, name in (("small", "rust -Oz"), ("release", "rust -O3")):
            own[name] = {"same exports": gzipped(natives[crate, profile], glue)}
        for kind in KINDS:
            # A module of `comb` for the clock has more than its exports.
            some = whole if crate == "comb" else ours
            own[kind] = {"same exports": gzipped(some[crate, kind], glue), "all": gzipped(whole[crate, kind], glue)}
    print(f"bytes, gzipped with {gzipped(glue)} of glue: of the same exports, and of all")
    for crate, own in sizes.items():
        for kind, it in own.items():
            print(f"  {crate:9} {kind:12} {it['same exports']:8} {it.get('all', ''):8}")

    work = {}
    for crate in [*crates, "collections"]:
        files = {"mir2js": scripts[crate]["some"]}
        if crate != "collections":
            files |= {"rust -O3": natives[crate, "release"], "rust -Oz": natives[crate, "small"]}
        files |= {kind: ours[crate, kind] for kind in TIMED}
        files = {kind: str(it) for kind, it in files.items()}
        work[crate] = {"files": files, "mir": str(REPO / "rattle" / crate / "mir"), "functions": CASES.get(crate, [])}
    argument = json.dumps({"glue": str(glue), "crates": work, "micro": str(micro)})
    print("load average", *os.getloadavg(), flush=True)
    with ThreadPoolExecutor() as pool:
        all_ = {engine: pool.submit(run, *command, HERE / "bench.mjs", argument) for engine, command in ENGINES.items()}
        times = {engine: json.loads(it.result()) for engine, it in all_.items()}
    print("load average", *os.getloadavg())
    (OUT / "found.json").write_text(json.dumps({"sizes": sizes, "times": times}, indent=1))

    for engine, found in times.items():
        print(f"{engine}: nanoseconds, and for moq the geometric mean of each function's time beside mir2js's")
        micro_ = found.pop("micro")
        for crate, functions in found.items():
            if crate.startswith("moq_"):
                kinds = next(iter(functions.values()))["given"]
                for kind in kinds:
                    total = sum(it["given"][kind] for it in functions.values()) / 1e6
                    beside = mean([it["given"][kind] / it["given"]["mir2js"] for it in functions.values()])
                    print(f"  {crate:11} {'all cases':16} {kind:12} {total:9.2f} ms {beside:6.2f}x")
                continue
            for function, ways in functions.items():
                for way, kinds in ways.items():
                    print(f"  {crate:11} {function:16} {way:6}", *(f"{kind} {it:.1f}" for kind, it in kinds.items()), sep="  ")
        for length, copies in micro_["copies"].items():
            print(f"  {length:>6} bytes ", *(f"{way} {it:.1f}" for way, it in copies.items()), sep="  ")
        print("  a read of a struct", *(f"{way} {it:.2f}" for way, it in micro_["casts"].items()), sep="  ")


if __name__ == "__main__":
    main()
