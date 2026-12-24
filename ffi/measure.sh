#!/usr/bin/env bash
# Measures the TypeScript and Python that rust2 writes for `rattle2-moq`: the size of the .wasm, what crosses for each call and
# how long that takes. Nothing here fails on a number.
set -euo pipefail

cd "$(dirname "$0")/.."
repo=$PWD
mkdir -p .tmp
# Always the same folder, which one run uses at a time and starts empty. To Cargo, the same crate elsewhere is another one.
exec 9>.tmp/ffi.lock
flock 9
out=$PWD/.tmp/ffi
trap 'rm -rf "$out"' EXIT
rm -rf "$out"
mkdir "$out"

# A facade with only the items of one of our two crates, or with none, for what rust2's own code and `std` take.
part() {
	mkdir -p "$out/$1/src"
	cat >"$out/$1/Cargo.toml" <<-EOF
		[package]
		name = "rattle2-moq"
		version = "0.0.0"
		edition = "2024"

		[dependencies]
		moq_wire = { path = "$repo/generated/moq_wire" }
		slab = { path = "$repo/generated/slab" }

		[workspace]
	EOF
	echo "$2" >"$out/$1/src/lib.rs"
	cp Cargo.lock "$out/$1/"
	rust2-ffi --out "$out/$1/ffi" --manifest-path "$out/$1/Cargo.toml" --target wasm32-wasip1
	sizes "$1" "$out/$1/ffi"
}
# Both levels at once, as they share no output.
sizes() {
	local level
	size "$@" 3 &
	local faster=$!
	size "$@" z
	wait "$faster"
	for level in 3 z; do cat "$2/$level.row"; done >"$out/sizes.$1"
}
size() {
	local target=$2/target-$3
	local wasm=$target/wasm32-wasip1/release/rattle2_moq.wasm
	CARGO_PROFILE_RELEASE_OPT_LEVEL=$3 CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
		CARGO_PROFILE_RELEASE_STRIP=symbols cargo build --release --manifest-path "$2/Cargo.toml" \
		--target-dir "$target" --target wasm32-wasip1 --features web
	gzip -9 -c "$wasm" >"$2/$3.gz"
	echo "| $1 | $3 | $(stat -c %s "$wasm") | $(stat -c %s "$2/$3.gz") |" >"$2/$3.row"
}

{
	ffi/build.sh "$out/built" &
	jobs=($!)
	part both "$(grep -v '^#!\[' ffi/src/lib.rs)" &
	jobs+=($!)
	part messages "$(sed '/^pub use slab/d; /^#!\[/d' ffi/src/lib.rs)" &
	jobs+=($!)
	part cache "$(sed '/^pub use moq_wire/,/^};/d; /^#!\[/d' ffi/src/lib.rs)" &
	jobs+=($!)
	part neither 'pub fn nothing() {}' &
	jobs+=($!)
	for job in "${jobs[@]}"; do wait "$job"; done
	cp ffi/measure.ts "$out/built/"
	echo '{ "type": "module" }' >"$out/built/package.json"
	cc -O1 -fno-builtin -shared -fPIC ffi/copies.c -o "$out/copies.so"
} >&2

echo "| Exports | \`opt-level\` | Bytes of .wasm | Gzipped |"
echo "|---|---|---|---|"
cat "$out"/sizes.{both,messages,cache,neither}
echo
echo "| TypeScript, 1,200-byte payloads | Calls of the module | Bytes in | Bytes out | Which |"
echo "|---|---|---|---|---|"
node "$out/built/measure.ts" count
echo
export PYTHONPATH=$out/built/ffi/python
echo "| Python | Copies of the payload by Rust | By Python and its glue |"
echo "|---|---|---|"
LD_PRELOAD=$out/copies.so python3 ffi/measure.py count
echo
echo "Nanoseconds for each call, the median of several rounds"
# One after the other, so that neither slows the other.
node "$out/built/measure.ts" time
python3 ffi/measure.py time
