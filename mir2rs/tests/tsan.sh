#!/usr/bin/env bash
# tsan.sh CARGO_ARGUMENTS...: runs cargo with ThreadSanitizer, which finds data races, also in `std`, which this builds.
set -euo pipefail

# Stable Rust has the sanitizer, but not the flags for it.
export RUSTC_BOOTSTRAP=1 RUSTFLAGS=-Zsanitizer=thread
export CARGO_PROFILE_TEST_OPT_LEVEL=2 CARGO_PROFILE_DEV_OPT_LEVEL=2
CARGO_BUILD_TARGET=$(rustc -vV | sed -n 's/^host: //p')
export CARGO_BUILD_TARGET
exec cargo "$@" -Zbuild-std
