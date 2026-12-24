#!/usr/bin/env bash
# Compares the TypeScript, Python and C that rust2 writes for `rattle2-moq` with what the Rust answers.
set -euo pipefail

cd "$(dirname "$0")/.."
# On the checkout's own disk, since all agents share /tmp.
mkdir -p "$PWD/.tmp"
out=$(mktemp -d -p "$PWD/.tmp")
trap 'rm -rf "$out"' EXIT

ffi/build.sh "$out/built" &
build=$!
cargo run --release -p rattle2-moq --example vectors -- rattle/moq_wire/moq.txt >"$out/vectors.jsonl"
wait "$build"

typescript() {
	cp ffi/test.ts ffi/node.d.ts "$out/built/"
	echo '{ "type": "module" }' >"$out/built/package.json"
	tsc --noEmit --strict --module nodenext --target esnext --allowImportingTsExtensions --skipLibCheck "$out"/built/{node.d,test}.ts
	node "$out/built/test.ts" "$out/vectors.jsonl"
}
c() {
	cc -std=c11 -Wall -Wextra -Werror -I "$out/built/ffi/include" ffi/test.c -L "$out/built/c" -lrattle2_moq -Wl,-rpath,"$out/built/c" -o "$out/test"
	"$out/test"
}
typescript &
jobs=($!)
c &
jobs+=($!)
PYTHONPATH=$out/built/ffi/python python3 ffi/test.py "$out/vectors.jsonl"
for job in "${jobs[@]}"; do wait "$job"; done
