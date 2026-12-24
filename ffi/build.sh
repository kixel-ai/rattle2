#!/usr/bin/env bash
# build.sh OUT
#
# Has rust2 write the C, Python and TypeScript bindings to the new folder OUT, and builds each. OUT/ffi/python is the module,
# OUT/web the TypeScript with its .wasm, and OUT/c the header's library. All of OUT is new, but Cargo keeps what it compiled in
# .tmp/target-ffi, which one run uses at a time.
set -euo pipefail

cd "$(dirname "$0")/.."
out=$1
targets=.tmp/target-ffi
mkdir -p "$targets"
exec 8>"$targets.lock"
flock 8
host=$(rustc -vV | sed -n 's/^host: //p')
rust2-ffi --out "$out/ffi" --manifest-path ffi/Cargo.toml --target wasm32-wasip1 --target "$host"
mkdir -p "$out/node_modules/@rust2" "$out/c"
rust2-ffi --std "$out/std"
mv "$out/std/web" "$out/node_modules/@rust2/std"

# Each has its own features, and so shares nothing with the others.
build() {
	cargo build --release --manifest-path "$out/ffi/Cargo.toml" --target-dir "$targets/$1" "${@:2}"
}
build wasm --features web --target wasm32-wasip1 &
jobs=($!)
build python --features python &
jobs+=($!)
build c &
jobs+=($!)
for job in "${jobs[@]}"; do wait "$job"; done

mv "$out/ffi/web" "$out/web"
cp "$targets/wasm/wasm32-wasip1/release/rattle2_moq.wasm" "$out/web/"
cp "$targets/python/release/librattle2_moq.so" "$out/ffi/python/"
cp "$targets/c/release/librattle2_moq.so" "$out/c/"
