#!/usr/bin/env python3
"""maps.py RUST2

Compares Rattle's own `BTreeMap`, as `mir2js` writes it, with the B-tree that rust2 has for TypeScript, whose checkout is in RUST2:
how fast each step is in V8 and in Bun, and how large each is, minified and gzipped. It takes about a minute."""

import json
import subprocess
import sys
from pathlib import Path

import run as bench

# How many keys a step makes for each entry. `keys` does nothing else, so its time comes off.
STEPS = {"keys": 0, "fill": 1, "find": 1, "near": 2, "forth": 0, "back": 0, "remove": 1, "drain": 0}
RUNS = 2


def main(rust2):
    bench.OUT.mkdir(parents=True, exist_ok=True)
    bench.write("collections")
    runtime = rust2.resolve() / "nightly/ts/runtime/rs"
    entry = bench.OUT / "rust2.ts"
    names = ["New", "Insert", "Len", "GetMut", "Iter", "Range", "Remove", "Pop"]
    names = ", ".join([f"btree{it}" for it in names] + ["cmp", "cmpStr", "cmpTuple"])
    entry.write_text(f'export {{ {names} }} from "{runtime}/collections.ts";\nexport {{ DONE }} from "{runtime}/iter.ts";\n')
    paths = [bench.bundle(bench.OUT / "collections/index.ts", "collections"), bench.bundle(entry, "rust2")]
    print("size, minified")
    print(f"  ours, for 3 maps  {bench.size(paths[0])}\n  rust2's           {bench.size(paths[1])}")
    script = Path(__file__).with_suffix(".mjs")
    for engine, command in bench.ENGINES.items():
        started = [subprocess.Popen([*command, script, *paths], stdout=subprocess.PIPE, text=True) for _ in range(RUNS)]
        printed = [it.communicate()[0] for it in started]
        if any(it.returncode for it in started):
            sys.exit(f"maps.py: {engine} failed")
        print(f"nanoseconds for each entry in {engine}, ours / rust2's")
        print(" " * 15 + "".join(f"{it:>14}" for it in list(STEPS)[1:]))
        for rows in zip(*map(json.loads, printed)):
            least = [[min(it) for it in zip(*(row[kind] for row in rows))] for kind in ("ours", "rust2")]
            cells = [[time - keys * own[0] for time, keys in zip(own, STEPS.values())][1:] for own in least]
            text = "".join(f"{f'{a:.0f} / {b:.0f}':>14}" for a, b in zip(*cells))
            print(f"{rows[0]['name']:8}{rows[0]['count']:>7}{text}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(Path(sys.argv[1]))
