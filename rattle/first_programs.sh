#!/usr/bin/env bash
# first_programs.sh [NAME...]
#
# Translates Rattle's own `tests/first_programs`, and compares what they print with Rattle's `expected.txt`: in debug,
# where rustc checks for undefined behavior, in release and under AddressSanitizer. Also builds each for wasm32.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
rattle/sandbox.sh bash -c 'cd /ours && bazel build --nobuild //mirtext @rattle//tests/first_programs/...'

# As in mir.sh, only a pipe leaves the sandbox.
rattle/sandbox.sh --offline /ours/first_programs/print.sh "$@" | awk -v out="$work" '
	/^== / { file = $2 ~ /^[a-z_]+$/ ? out "/" $2 ".mir" : ""; next }
	file { print > file }'

cargo build -q -p mir2rs
cp mir2rs/src/rt.rs "$work/rt.rs"
export work mir2rs=${CARGO_TARGET_DIR:-target}/debug/mir2rs RUSTC_BOOTSTRAP=1
build() {
	set -euo pipefail
	name=$1
	folder=$work/programs/$name
	mkdir -p "$folder"
	if ! "$mir2rs" --entries "$name::main" <"$work/$name.mir" >"$folder/mir.rs" 2>"$work/log"; then
		echo "$name: refused, $(cat "$work/log")" && exit 1
	fi
	cp "$work/rt.rs" "$folder"
	echo 'mod mir; mod rt; fn main() -> std::process::ExitCode { unsafe { mir::main() }.into() }' >"$folder/main.rs"
	compile() { rustc --edition 2024 -Awarnings "$@" "$folder/main.rs"; }
	compile -Cdebug-assertions=on -o "$folder/debug"
	compile -Copt-level=3 -o "$folder/release"
	# With fewer optimizations, rustc takes functions such as `ptr::read` from `core`'s own build, which checks nothing.
	compile -Copt-level=2 -Cdebug-assertions=on -Zsanitizer=address -o "$folder/asan"
	compile -Copt-level=1 --target wasm32-unknown-unknown -o "$work/$name.wasm"
}
export -f build
find "$work" -name '*.mir' -printf '%f\n' | sed 's/\.mir$//' | sort | xargs -P 6 -I{} bash -c 'build {}'

# They come from Rattle's repository, so they run in the sandbox too.
tar -C "$work/programs" -c . | rattle/sandbox.sh --offline /ours/first_programs/run.sh
