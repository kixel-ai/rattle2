#!/usr/bin/env bash
# simd.sh [SET...]
#
# Runs the runtime's tests of vectors and those of the crates that use them on each set of registers that `mir2rs/src/simd.rs` has,
# or only on these: avx2, scalar, simd128 or neon. `cargo test` covers SSE2 on x86-64, which always has it.
set -euo pipefail

cd "$(dirname "$0")/../.."
packages=$(rattle/snek.sh rs packages simd)
mapfile -t crates <<<"$packages"
# QEMU takes a minute longer without optimizations. The debug checks stay.
export CARGO_PROFILE_TEST_OPT_LEVEL=2 CARGO_PROFILE_DEV_OPT_LEVEL=2
export CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime
# Rust has all that this target links with, so it needs no C compiler.
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
if [ "$(uname -m)" != aarch64 ]; then export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER=qemu-aarch64; fi
# A test aborts on purpose, and QEMU would leave a core file of that here.
ulimit -c 0

tests() {
	local target=()
	case $1 in
	avx2) flags=-Ctarget-feature=+avx2 ;;
	scalar) flags="--cfg mir2rs_scalar" ;;
	simd128) flags=-Ctarget-feature=+simd128 target=(--target wasm32-wasip1) ;;
	neon)
		flags="" target=(--target aarch64-unknown-linux-musl)
		if [ "$(uname -m)" != aarch64 ]; then export RATTLE2_EMULATOR=qemu-aarch64; fi
		;;
	*)
		echo "simd.sh: no such registers: $1" >&2
		exit 2
		;;
	esac
	RUSTFLAGS=$flags cargo test -p mir2rs --lib "${target[@]}" -- simd
	RUSTFLAGS=$flags cargo test "${crates[@]/#/-p}" --tests "${target[@]}"
}

sets=("$@")
if [ $# = 0 ]; then
	sets=(scalar simd128)
	# Only this kind of machine runs AVX2.
	if [ "$(uname -m)" = x86_64 ]; then sets+=(avx2); fi
	# QEMU runs Linux programs only on Linux.
	if [ "$(uname)" = Linux ]; then sets+=(neon); fi
fi
jobs=()
for it in "${sets[@]}"; do
	tests "$it" &
	jobs+=("$!")
done
for job in "${jobs[@]}"; do wait "$job"; done
