#!/usr/bin/env bash
# Compares the TypeScript, Python and C that rust2 writes for `rattle2-moq` with what the Rust answers. The TypeScript runs in
# Node and in headless Chromium, and the C with AddressSanitizer.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
# Always the same folder, which one run uses at a time and starts empty. To Cargo, the same crate elsewhere is another one.
exec 9>.tmp/ffi.lock
flock 9
out=$PWD/.tmp/ffi
trap 'rm -rf "$out"' EXIT
rm -rf "$out"
mkdir "$out"

ffi/build.sh "$out/built" &
build=$!
cargo run --release -p rattle2-moq --example vectors -- rattle/moq_wire/moq.txt >"$out/vectors.jsonl"
wait "$build"

# The loop below calls these three.
# shellcheck disable=SC2329
typescript() {
	cp ffi/{test.ts,node.d.ts,browser.mjs} "$out/built/"
	echo '{ "type": "module" }' >"$out/built/package.json"
	tsc --noEmit --strict --module nodenext --target esnext --allowImportingTsExtensions --skipLibCheck "$out"/built/{node.d,test}.ts
	node --disable-warning=ExperimentalWarning "$out/built/browser.mjs" "$out/vectors.jsonl"
}
# shellcheck disable=SC2329
c() {
	local header=$out/built/ffi/include/rattle2_moq.h it
	python3 ffi/calls.py "$header" >"$out/calls.c"
	cp ffi/test.c "$out/"
	for it in test calls; do
		cc -std=c11 -D_GNU_SOURCE -Wall -Wextra -Werror -fsanitize=address,undefined -I "$out/built/ffi/include" "$out/$it.c" -L "$out/built/c" -lrattle2_moq -Wl,-rpath,"$out/built/c" -o "$out/$it"
	done
	"$out/test"
	python3 ffi/calls.py "$out/vectors.jsonl" "$header" "$out/calls"
}
# shellcheck disable=SC2329
python() {
	PYTHONPATH=$out/built/ffi/python python3 ffi/test.py "$out/vectors.jsonl"
}
# Each says what it finds, whatever the others do.
jobs=()
for language in typescript python c; do
	"$language" &
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
exit "$failed"
