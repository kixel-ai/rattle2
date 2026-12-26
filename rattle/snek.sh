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

exec cargo run -q --manifest-path "$(dirname "$0")/../Cargo.toml" -p snek -- "$@"
