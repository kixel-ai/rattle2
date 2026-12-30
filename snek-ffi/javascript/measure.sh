#!/usr/bin/env bash
# measure.sh
#
# Measures the size of the combined WebAssembly package of `snek js` and of each of its crates alone, the size of the native addons, and what
# calls through both cost. Nothing here fails on a number.
set -euo pipefail

cd "$(dirname "$0")/../.."
mkdir -p .tmp
exec 9>.tmp/javascript-measure.lock
flock 9
out=$PWD/.tmp/javascript-measure
[ -n "${KEEP:-}" ] || trap 'rm -rf "$out"' EXIT
rm -rf "$out"
own=$PWD/snek-ffi/javascript
mkdir -p "$out"/{node/node_modules,web}

package() {
	local to=$out/node/node_modules/$1
	rattle/snek.sh ffi "$1" --lang node --out "$out/made/$1"
	cp -r "$out/made/$1/node" "$to"
	nix develop .#llvm --command rattle/snek.sh c "$1_node" --name "$1" --node --out "$out/library/$1"
	cp "$out/library/$1/$1.node" "$to/"
}

# The package of a crate, or of `ffi`, which has all of them: for speed, and as small as it gets.
web() {
	rattle/snek.sh js "$1" --out "$out/web/$1"
	rattle/snek.sh js "$1" --size --out "$out/web/$1-size"
}

crates=(ffi moq_wire slab moq_auth moq_mux_core)
{
	jobs=()
	for it in slab moq_wire; do
		package "$it" &
		jobs+=($!)
	done
	for it in "${crates[@]}"; do
		web "$it" &
		jobs+=($!)
	done
	for it in "${jobs[@]}"; do wait "$it"; done
	cc -O1 -fno-builtin -shared -fPIC ffi/copies.c -o "$out/copies.so"
	cc -shared -fPIC -isystem "$(node -p 'process.config.variables.node_prefix')/include/node" "$own/measure.c" -o "$out/counter.node"
} >&2

echo "| Bytes of the addon | \`snek ffi\` |"
echo "|---|---:|"
for it in slab moq_wire; do
	echo "| \`$it\` | $(stat -c %s "$out/node/node_modules/$it/$it.node") |"
done
echo
echo "| The .wasm of \`snek js\` | Bytes | Gzipped | With \`--size\` | Gzipped |"
echo "|---|---:|---:|---:|---:|"
for it in "${crates[@]}"; do
	row="| \`$it\` |"
	for wasm in "$out/web/$it/index.wasm" "$out/web/$it-size/index.wasm"; do
		row+=" $(stat -c %s "$wasm") | $(gzip -9 -c "$wasm" | wc -c) |"
	done
	echo "$row"
done
echo
LD_PRELOAD=$out/copies.so node "$own/measure.mjs" count "$out/node" "$out/counter.node"
echo
node "$own/measure.mjs" cross "$out/web/ffi"
echo
node "$own/measure.mjs" time "$out/node" "$out/web/ffi"
