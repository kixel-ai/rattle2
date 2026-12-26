#!/usr/bin/env bash
# first_programs.sh [NAME...]
#
# Translates Rattle's own `tests/first_programs`, and compares what they print with Rattle's `expected.txt`: in debug,
# where rustc checks for undefined behavior, in release and under AddressSanitizer. Also builds each for wasm32.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
pins=$(rattle/snek.sh pins)
eval "$pins"
programs=$RATTLE_CACHE/src/rattle/tests/first_programs
if [ $# = 0 ]; then
	for folder in "$programs"/*/; do set -- "$@" "$(basename "$folder")"; done
fi

rattle/sandbox.sh --offline --proofs python3 -I /ours/steps.py mirtext
for name; do
	# Some sources are links into the rest of Rattle's checkout, which a proof doesn't see. No link may lead elsewhere.
	source=$(realpath -e "$programs/$name/src/main.rt")
	[[ $source = "$RATTLE_CACHE/src/"* ]] || { echo "error: $source is outside of Rattle's checkout" >&2 && exit 1; }
	mkdir -p "$work/crates/$name/src"
	cp "$source" "$work/crates/$name/src/main.rt"
	rattle/snek.sh prove "$work/crates/$name"
	# Only a pipe leaves the sandbox.
	rattle/sandbox.sh --offline --proofs /proofs/mirtext program "/proofs/$name.mir" "$name::main" >"$work/$name.json"
done

cargo build -q -p snek
cp mir2rs-rt/src/{rt,simd}.rs "$work"
export work snek=${CARGO_TARGET_DIR:-target}/debug/snek RUSTC_BOOTSTRAP=1
build() {
	set -euo pipefail
	name=$1
	folder=$work/programs/$name
	mkdir -p "$folder"
	if ! "$snek" rs emit --entries "$name::main" <"$work/$name.json" >"$folder/mir.rs" 2>"$work/log"; then
		echo "$name: refused, $(cat "$work/log")" && exit 1
	fi
	cp "$work"/{rt,simd}.rs "$folder"
	echo 'mod mir; mod rt; mod simd; fn main() -> std::process::ExitCode { unsafe { mir::main() }.into() }' >"$folder/main.rs"
	compile() { rustc --edition 2024 -Awarnings "$@" "$folder/main.rs"; }
	compile -Cdebug-assertions=on -o "$folder/debug"
	compile -Copt-level=3 -o "$folder/release"
	# With fewer optimizations, rustc takes functions such as `ptr::read` from `core`'s own build, which checks nothing.
	compile -Copt-level=2 -Cdebug-assertions=on -Zsanitizer=address -o "$folder/asan"
	compile -Copt-level=1 --target wasm32-unknown-unknown -o "$work/$name.wasm"
}
export -f build
find "$work" -name '*.json' -printf '%f\n' | sed 's/\.json$//' | sort | xargs -P 6 -I{} bash -c 'build {}'

# They come from Rattle's repository, so they run in the sandbox too.
tar -C "$work/programs" -c . | rattle/sandbox.sh --offline /ours/first_programs/run.sh
