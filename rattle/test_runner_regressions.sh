#!/usr/bin/env bash
# Self-contained regressions for the native runner and its test-only proof paths.
set -euo pipefail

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

if [ "$(uname -s)" = Linux ]; then
	cc -std=c23 -g -O1 -Wall -Wextra -Werror -fsanitize=address,undefined -fno-sanitize-recover=all \
		-o "$work/process_test" rattle/snek_runner/process_test.c
else
	nix/with-llvm.sh clang -std=c17 -Wall -Wextra -Werror -o "$work/process_test" rattle/snek_runner/process_test.c
fi
"$work/process_test"

XDG_CACHE_HOME="$cache" SNEK_WORKER="$(realpath "$SNEK_BIN")" \
	cargo test -q --target-dir "${CARGO_TARGET_DIR:-$PWD/.tmp/targets/setup/ffi}" -p snek --bin snek \
	--no-default-features --features ffi,llvm runner:: -- --ignored

if [ "$(uname -s)" = Linux ]; then
	rattle/test_for_tests.sh
	rattle/test_library.sh
fi
