#!/usr/bin/env bash
# asan.sh CARGO_ARGUMENTS...: runs cargo with AddressSanitizer, which also finds leaks.
set -euo pipefail

# Stable Rust has the sanitizer, but not the flag for it.
export RUSTC_BOOTSTRAP=1 RUSTFLAGS=-Zsanitizer=address
# On a Mac it looks for leaks only when asked to.
export ASAN_OPTIONS=detect_leaks=1${ASAN_OPTIONS:+:$ASAN_OPTIONS}
# With no optimizations, rustc takes functions such as `ptr::read` from `core`'s own build, which checks nothing.
export CARGO_PROFILE_TEST_OPT_LEVEL=2 CARGO_PROFILE_DEV_OPT_LEVEL=2
CARGO_BUILD_TARGET=$(rustc -vV | sed -n 's/^host: //p')
export CARGO_BUILD_TARGET
exec cargo "$@"
