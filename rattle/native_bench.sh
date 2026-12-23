#!/usr/bin/env bash
# native_bench.sh sim | bench [SWOLE_ARGUMENTS...]
#
# Measures calls between native Rattle and foreign code, beside the same work in Rust alone. `sim` counts instructions, but
# not the kernel's, and `bench` times. It needs the shell of `nix develop .#bench`. Nothing proves what it measures.
set -euo pipefail

cd "$(dirname "$0")/.."
case ${1:-} in
sim | bench) ;;
*)
	sed -n '2,5p' "$0" >&2
	exit 2
	;;
esac
crates=(rattle/{rangemap,kuic_base,kuic_fields,kuic_packet,native_crypto,native_udp,native_bench})
rattle/prove.sh --unproved --foreign "${crates[@]}"
env -u LIBURING_INCLUDE -u LIBURING_LIB cargo build --release --manifest-path native/bench/Cargo.toml -p native-bench-image --target-dir .tmp/native
rattle/prove.sh --unproved --image .tmp/native/release/libnative_bench_image.so "${crates[@]}"

# The shared object is what Rattle's linker wrote, so all that loads it stays in the sandbox, which has no network and none
# of our folders but these. Cargo builds the benchmarks in there, from these copies of what they depend on.
mkdir -p .tmp/native_bench/target native/bench/target
cargo vendor --locked --quiet --manifest-path native/bench/Cargo.toml .tmp/native_bench/vendor >/dev/null
sources=()
for it in Cargo.toml Cargo.lock rust-toolchain.toml native .tmp/native_bench/vendor; do sources+=(--ro-bind "$PWD/$it" "$PWD/$it"); done
# shellcheck disable=SC2016 # The inner Bash expands them.
exec rattle/sandbox.sh --offline --read-proofs "${sources[@]}" \
	--bind "$PWD/.tmp/native_bench/target" "$PWD/native/bench/target" \
	bash -euc '
		export PATH=$1 LIBURING_INCLUDE=$2 LIBURING_LIB=$3 CARGO_HOME=/tmp/cargo CARGO_NET_OFFLINE=true
		export RATTLE2_NATIVE_BENCH=/proofs/native_bench-unproved
		mkdir "$CARGO_HOME"
		printf "[source.crates-io]\nreplace-with = \"copies\"\n[source.copies]\ndirectory = \"%s\"\n" \
			"$4/.tmp/native_bench/vendor" >"$CARGO_HOME/config.toml"
		cd "$4/native/bench"
		exec swole "${@:5}" -- -p native-bench --bench native
	' bash "$PATH" "$LIBURING_INCLUDE" "$LIBURING_LIB" "$PWD" "$@"
