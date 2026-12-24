#!/usr/bin/env bash
# miri.sh CARGO_ARGUMENTS...: runs `cargo miri` of the nightly shell, which finds undefined behavior and leaks.
#
# `just miri` runs each crate that didn't pass before, and with arguments the tests that they select. A new crate or test
# runs too. A test that Miri can't run, or not in minutes, says so with `cfg_attr(miri, ignore = "...")`.
set -euo pipefail

for it; do
	# Cargo ignores it next to `--workspace`, and all tests would run.
	if [[ " $* " == *" --workspace "* && ($it == -p* || $it == --package*) ]]; then
		echo "miri.sh: select a crate with -E 'package(NAME)' instead of $it" >&2
		exit 2
	fi
done
# mbx only knows the stable toolchain.
PATH=$(tr ':' '\n' <<<"$PATH" | grep -v mbx | paste -sd:)
export PATH MIRIFLAGS=-Zmiri-strict-provenance
unset RUSTC_WRAPPER
root=$(cd "$(dirname "$0")/../.." && pwd)
exec nix develop "$root#nightly" --command cargo miri "$@"
