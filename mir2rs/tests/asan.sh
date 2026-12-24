#!/usr/bin/env bash
# asan.sh [CARGO_ARGUMENTS...]: runs cargo with AddressSanitizer, which also finds leaks. Without arguments, runs the tests of
# the packages that a `snek.toml` has `asan` for.
set -euo pipefail

if [ $# = 0 ]; then
	packages=$("$(dirname "$0")/../../rattle/snek.sh" rs packages asan)
	mapfile -t crates <<<"$packages"
	set -- test "${crates[@]/#/-p}" --tests
fi
# Stable Rust has the sanitizer, but not the flag for it.
export RUSTC_BOOTSTRAP=1 RUSTFLAGS=-Zsanitizer=address
# With no optimizations, rustc takes functions such as `ptr::read` from `core`'s own build, which checks nothing.
export CARGO_PROFILE_TEST_OPT_LEVEL=2 CARGO_PROFILE_DEV_OPT_LEVEL=2
CARGO_BUILD_TARGET=$(rustc -vV | sed -n 's/^host: //p')
export CARGO_BUILD_TARGET
exec cargo "$@"
