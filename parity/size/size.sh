#!/usr/bin/env bash
# size.sh [CARGO_ARGUMENTS...]
#
# How many bytes the translated crates and those they port add to a `wasm32-wasip1` program, raw and gzipped, at the
# optimization levels "z", "s" and 3. A program that only reads and writes is taken away from each.
set -euo pipefail

cd "$(dirname "$0")"
target=wasm32-wasip1
logs=$(mktemp -d)
trap 'rm -rf "$logs"' EXIT

measure() {
	local dir=${CARGO_TARGET_DIR:-target}/$1
	local manifest
	for manifest in Cargo.toml net/Cargo.toml; do
		CARGO_PROFILE_RELEASE_OPT_LEVEL=$1 CARGO_TARGET_DIR=$dir cargo build --release --target "$target" --manifest-path "$manifest" "${@:2}" 2>"$logs/$1.err" ||
			{ cat "$logs/$1.err" >&2 && return 1; }
	done
	dir=$dir/$target/release
	size() { printf '%s %s\n' "$(stat -c %s "$dir/$1.wasm")" "$(gzip -9nc "$dir/$1.wasm" | wc -c)"; }
	read -r raw gzipped < <(size empty)
	for program in src/bin/*.rs net/*.rs; do
		program=$(basename "$program" .rs)
		if [ "$program" = empty ]; then continue; fi
		read -r own packed < <(size "$program")
		printf '%-6s %-20s %9d %9d\n' "$1" "$program" $((own - raw)) $((packed - gzipped))
	done
}

printf '%-6s %-20s %9s %9s\n' level program raw gzip
jobs=()
for level in z s 3; do
	measure "$level" "$@" >"$logs/$level" &
	jobs+=("$!")
done
for job in "${jobs[@]}"; do wait "$job"; done
cat "$logs"/{z,s,3}
