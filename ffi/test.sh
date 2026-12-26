#!/usr/bin/env bash
# test.sh [typescript | python]...
#
# Compares the TypeScript that rust2 writes for `rattle2-moq`, and the Python that `snek ffi` does for the library that library.toml
# is, with what the Rust answers. The TypeScript runs in Node and in headless Chromium. For C, C++ and Go, snek-ffi/libraries.sh calls
# that library.
#
# With arguments, it builds and runs only those of the two.
set -euo pipefail

known=(typescript python)
for it in "$@"; do
	[[ " ${known[*]} " = *" $it "* ]] || { echo "there is no \`$it\`, only ${known[*]}" >&2 && exit 2; }
done
languages=("$@")
[ $# != 0 ] || languages=("${known[@]}")

cd "$(dirname "$0")/.."
mkdir -p .tmp
# Always the same folder, which one run uses at a time and starts empty. To Cargo, the same crate elsewhere is another one.
exec 9>.tmp/ffi.lock
flock 9
out=$PWD/.tmp/ffi
trap 'rm -rf "$out"' EXIT
rm -rf "$out"
mkdir "$out"

jobs=()
for language in "${languages[@]}"; do
	case $language in
	typescript) ffi/build.sh "$out/built" typescript & ;;
	python) mkdir "$out/python" && LEVEL=1 snek-ffi/python/build.sh "$out/python" abi3 ffi & ;;
	esac
	jobs+=($!)
done
cargo run --locked --release -p rattle2-moq --example vectors -- rattle/moq_wire/mir/cases.txt >"$out/vectors.jsonl"
for job in "${jobs[@]}"; do wait "$job"; done

# The loop below calls these two.
# shellcheck disable=SC2329
typescript() {
	cp ffi/{test.ts,node.d.ts,browser.mjs} "$out/built/"
	echo '{ "type": "module" }' >"$out/built/package.json"
	tsc --noEmit --strict --module nodenext --target esnext --allowImportingTsExtensions --skipLibCheck "$out"/built/{node.d,test}.ts
	node --disable-warning=ExperimentalWarning "$out/built/browser.mjs" "$out/vectors.jsonl"
}
# shellcheck disable=SC2329
python() {
	PYTHONPATH=$out/python python3 ffi/test.py "$out/vectors.jsonl"
}
# Each says what it finds, whatever the others do.
jobs=()
for language in "${languages[@]}"; do
	"$language" &
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
exit "$failed"
