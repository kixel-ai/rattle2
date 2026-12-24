#!/usr/bin/env bash
# miri.sh [ARGUMENT...]: runs the tests of all crates with translated code in Miri, or those that these arguments of
# `cargo nextest run` select, such as names or `-E 'package(slab)'`. `just miri` calls this.
#
# A new crate or test runs too. A test that Miri can't run, or not in minutes, says so with `cfg_attr(miri, ignore = "...")`.
set -euo pipefail

cd "$(dirname "$0")/../.."
# mbx only knows the stable toolchain.
PATH=$(tr ':' '\n' <<<"$PATH" | grep -v mbx | paste -sd:)
export PATH MIRIFLAGS=-Zmiri-strict-provenance CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-target}/miri
unset RUSTC_WRAPPER
for it; do
	# Cargo ignores it next to `--workspace`, and all tests would run.
	if [[ $it == -p* || $it == --package* ]]; then
		echo "miri.sh: select a crate with -E 'package(NAME)' instead of $it" >&2
		exit 2
	fi
done
# Miri runs a program on one core, so nextest starts one for each test, as many at once as there are cores.
# These are `TOOLS` in gate.py, without translated code. Of those, `mir2rs` runs too, for the runtime's own tests.
cargo miri nextest run --no-fail-fast --workspace --exclude marks --exclude migrate --exclude parity --exclude rattle-native --exclude record --exclude snek --tests "$@"
# Miri runs the SSE2 of an x86-64 host. This is the loops that a target without vectors gets.
if [ $# = 0 ]; then
	RUSTFLAGS="--cfg mir2rs_scalar" cargo miri nextest run --no-fail-fast -p h264_transform -p wire_simd --test interpreter
fi
