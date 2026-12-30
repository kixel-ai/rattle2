#!/usr/bin/env bash
# snek.sh ARGUMENT...
#
# Runs this checkout's `snek`, for scripts that may be in any folder.
set -euo pipefail

if [ -n "${SNEK_BIN:-}" ]; then
	if [ ! -f "$SNEK_BIN" ] || [ ! -x "$SNEK_BIN" ]; then
		echo "SNEK_BIN is not an executable file: $SNEK_BIN" >&2
		exit 1
	fi
	# As with cargo run, let snek find this checkout even when called from elsewhere.
	export CARGO_MANIFEST_DIR
	CARGO_MANIFEST_DIR=$(realpath "$(dirname "$0")/../snek")
	exec "$(realpath "$SNEK_BIN")" "$@"
fi

repo=$(realpath "$(dirname "$0")/..")
core=(prove check fmt status explain fetch upload lookup list pins toolchain cache)
if [ "$#" -gt 0 ] && [[ " ${core[*]} " == *" ${1} "* ]]; then
	target_dir="${CARGO_TARGET_DIR:-$repo/.tmp/targets}/snek-core"
	# `ffi` writes the crates that Git doesn't have whole.
	features=(--features ffi)
	if [ "$(uname -m)" != x86_64 ]; then
		features=(--features "ffi,llvm")
	fi
	exec cargo run -q --manifest-path "$repo/Cargo.toml" -p snek --no-default-features "${features[@]}" --target-dir "$target_dir" -- "$@"
fi
target_dir="${CARGO_TARGET_DIR:-$repo/.tmp/targets}/snek-noncore"
exec cargo run -q --manifest-path "$repo/Cargo.toml" -p snek --target-dir "$target_dir" -- "$@"
