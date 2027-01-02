#!/usr/bin/env bash
# snek.sh ARGUMENT...
# snek.sh --binary COMMAND
#
# Runs this checkout's `snek`, for scripts that may be in any folder. With `--binary` it only builds the `snek` that would run this
# command and prints its path, for the SNEK_BIN of a script that runs it many times.
set -euo pipefail

binary=
if [ "${1:-}" = --binary ]; then
	[ "$#" = 2 ] || { echo "usage: snek.sh --binary COMMAND" >&2 && exit 2; }
	binary=yes
	shift
fi

if [ -n "${SNEK_BIN:-}" ]; then
	if [ ! -f "$SNEK_BIN" ] || [ ! -x "$SNEK_BIN" ]; then
		echo "SNEK_BIN is not an executable file: $SNEK_BIN" >&2
		exit 1
	fi
	if [ -n "$binary" ]; then exec realpath "$SNEK_BIN"; fi
	# As with cargo run, let snek find this checkout even when called from elsewhere.
	export CARGO_MANIFEST_DIR
	CARGO_MANIFEST_DIR=$(realpath "$(dirname "$0")/../snek")
	exec "$(realpath "$SNEK_BIN")" "$@"
fi

repo=$(realpath "$(dirname "$0")/..")
core=(prove check fmt status explain fetch upload lookup list lines pins toolchain stage-printers cache)
if [ "$#" -gt 0 ] && [[ " ${core[*]} " == *" ${1} "* ]]; then
	target_dir="${CARGO_TARGET_DIR:-$repo/.tmp/targets}/snek-core"
	# `ffi` writes the crates that Git doesn't have whole.
	# A crate can select hosted execution in its own manifest on any supported host.
	build=(-p snek --bin snek --no-default-features --features 'ffi llvm')
else
	target_dir="${CARGO_TARGET_DIR:-$repo/.tmp/targets}/snek-noncore"
	build=(-p snek --bin snek)
fi
build+=(-q --manifest-path "$repo/Cargo.toml" --target-dir "$target_dir")
# Share what Cargo compiles with quest.toml's [setup.snek], but not its executable, which a running `just ci` uses. This isn't
# CARGO_BUILD_BUILD_DIR, as `snek` would pass that on to the Cargo of each crate that it tests.
if [ -z "${CARGO_TARGET_DIR:-}" ]; then build+=(--config "build.build-dir='$repo/.tmp/targets/setup'"); fi
if [ -n "$binary" ]; then
	cargo build "${build[@]}"
	exec realpath "$target_dir/debug/snek"
fi
exec cargo run "${build[@]}" -- "$@"
