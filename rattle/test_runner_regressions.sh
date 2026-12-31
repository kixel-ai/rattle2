#!/usr/bin/env bash
# Self-contained regressions for the native runner and its test-only proof paths.
set -euo pipefail

# These checks exercise Linux process and runner behavior. The proof task keeps the host-specific parity checks on macOS.
if [ "$(uname -s)" != Linux ]; then
	echo "Skipped: runner regressions need Linux"
	exit 0
fi

cd "$(dirname "$0")/.."
work=$(mktemp -d)
cache=$(mktemp -d)
trap 'rm -rf "$work" "$cache"' EXIT

# The runner tests construct temporary crates and must never reuse or publish the host's proof receipts. Keep only the pinned
# standard library and runner executable available, as test_for_tests.sh does for its own isolated proof cache.
mkdir -p "$cache/snek"
for shared in git runners rattle; do
	ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/$shared" "$cache/snek/$shared"
done

if [ -z "${SNEK_BIN:-}" ]; then
	cargo build -q --target-dir "${CARGO_TARGET_DIR:-$PWD/.tmp/targets/setup}" -p snek --bin snek
	SNEK_BIN="${CARGO_TARGET_DIR:-$PWD/.tmp/targets/setup}/debug/snek"
fi
export SNEK_BIN

cc -std=c23 -g -O1 -Wall -Wextra -Werror -fsanitize=address,undefined -fno-sanitize-recover=all \
	-o "$work/process_test" rattle/snek_runner/process_test.c
"$work/process_test"

if [ "$(uname -m)" = aarch64 ]; then
	XDG_CACHE_HOME="$cache" SNEK_TEST_RUNNER="$PWD/.tmp/proofs/snek_runner-unproved" SNEK_WORKER="$SNEK_BIN" \
		cargo test -q --target-dir "${CARGO_TARGET_DIR:-$PWD/.tmp/targets/setup}" -p snek --bin snek runner:: -- --ignored
else
	XDG_CACHE_HOME="$cache" SNEK_WORKER="$(realpath "$SNEK_BIN")" \
		cargo test -q --target-dir "${CARGO_TARGET_DIR:-$PWD/.tmp/targets/setup}" -p snek --bin snek runner:: -- --ignored
fi
SNEK_BIN="$SNEK_BIN" rattle/test_for_tests.sh
rattle/test_library.sh
