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
rattle/snek.sh fetch --sources
external_kio=$(python3 -I rattle/kuic_packets_script/crates.py --bindings | awk -F '\t' '$1 == "kio" { print $2 }')
[ -n "$external_kio" ] || {
	echo "the pinned external kio is absent" >&2; exit 1
}
crates=("$external_kio" rattle/{history,kuic_varint,kuic_fields,kuic_packet,kuic_seal,kuic_keys,native_crypto,native_udp,native_bench})
rattle/snek.sh prove --foreign "${crates[@]}"
env -u LIBURING_INCLUDE -u LIBURING_LIB rattle/native_cargo.sh bench cargo build --release -p native-bench-image
rattle/snek.sh prove --unproved --image .tmp/native/bench/target/release/libnative_bench_image.so "${crates[@]}"
exec rattle/native_cargo.sh bench env SNEK_NATIVE_BENCH=/proofs/native_bench-unproved swole "$@" -- -p native-bench --bench native
