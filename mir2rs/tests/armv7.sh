#!/usr/bin/env bash
# armv7.sh [CARGO_ARGUMENTS...]
#
# Runs the tests of `boundary`, `comb`, `rangemap`, `slab`, `worker`, `wait`, `hls`, `fanout`, `kongest`, `moq_wire`, `moq_auth`, `moq_route`, `moq_model`,
# `moq_track`, `moq_session`, `kuic_base`, `kuic_buffer`, `kuic_wire`, `kuic_ids`, `h264_transform`, `wire_simd`, `moq_archive`, `kodecs_rtmp_wire`, `kodecs_h265`, `moq_mux_core` and the runtime on 32-bit ARM, in QEMU, and checks that it refuses `spike`, which Rattle proved only for x86-64. With arguments, it only
# runs cargo for that target.
set -euo pipefail

cd "$(dirname "$0")/../.."
target=armv7-unknown-linux-musleabihf
# Rust has all that this target links with, so it needs no C compiler.
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_LINKER=rust-lld
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_RUNNER=qemu-arm RATTLE2_EMULATOR=qemu-arm
# QEMU takes a minute longer without optimizations. The debug checks stay.
export CARGO_PROFILE_TEST_OPT_LEVEL=2 CARGO_PROFILE_DEV_OPT_LEVEL=2
# A test aborts on purpose, and QEMU would leave a core file of that here.
ulimit -c 0
if [ $# -gt 0 ]; then exec cargo "$@" --target "$target"; fi

# Rust's `rangemap`, which ours is compared with, has the same name.
crates=(boundary comb rangemap@0.0.0 slab rattle-slab worker rattle-worker wait rattle-wait hls fanout kongest moq_wire moq_auth moq_route moq_model rattle-model moq_track moq_session rattle-track kuic_base kuic_buffer rattle-kuic-buffer kuic_wire kuic_ids h264_transform wire_simd moq_archive kodecs_rtmp_wire kodecs_h265 moq_mux_core rattle-mux)
packages=("${crates[@]/#/-p}")
cargo build "${packages[@]}" --target armv7-unknown-linux-gnueabihf
if output=$(cargo build -p spike --target "$target" 2>&1); then
	echo "spike builds for armv7"
	exit 1
fi
grep -F "Rattle proved \`spike\` only for x86_64-linux, which has 64 bits" <<<"$output"
cargo test "${packages[@]}" --tests --target "$target" --no-run
cargo test -p mir2rs --lib --target "$target" --no-run
if [ "$(uname)" != Linux ]; then
	echo "QEMU runs Linux programs only on Linux, so this only built the tests"
	exit
fi
# The runtime's own tests, such as those of the futex.
cargo test -p mir2rs --lib --target "$target" &
jobs=("$!")
for crate in "${crates[@]}"; do
	cargo test -p "$crate" --tests --target "$target" &
	jobs+=("$!")
done
for job in "${jobs[@]}"; do wait "$job"; done
