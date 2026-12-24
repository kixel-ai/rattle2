#!/usr/bin/env bash
# tsan.sh [CARGO_ARGUMENTS...]: runs cargo with ThreadSanitizer, which finds data races, also in `std`, which this builds. Without
# arguments, runs the tests with threads of the packages that a `snek.toml` has `tsan` for.
set -euo pipefail

if [ $# = 0 ]; then
	packages=$("$(dirname "$0")/../../rattle/snek.sh" rs packages tsan)
	mapfile -t crates <<<"$packages"
	set -- test "${crates[@]/#/-p}" --lib --test threads
fi
# Stable Rust has the sanitizer, but not the flags for it.
export RUSTC_BOOTSTRAP=1 RUSTFLAGS=-Zsanitizer=thread
export CARGO_PROFILE_TEST_OPT_LEVEL=2 CARGO_PROFILE_DEV_OPT_LEVEL=2
CARGO_BUILD_TARGET=$(rustc -vV | sed -n 's/^host: //p')
export CARGO_BUILD_TARGET
exec cargo "$@" -Zbuild-std
