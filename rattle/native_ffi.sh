#!/usr/bin/env bash
# Proves rattle/native_ffi with the pinned Rattle, links it with its foreign code, compares the axioms of its verdict with
# the committed ones, runs it, and checks that planted bugs are refused.
set -euo pipefail

cd "$(dirname "$0")/.."
crates=(rattle/{rangemap,kuic_base,kuic_fields,kuic_packet,native_crypto,native_udp,native_ffi})
rattle/snek.sh prove --foreign "${crates[@]}"
rattle/native_cargo.sh image cargo build --release
rattle/snek.sh prove --image .tmp/native/image/target/release/native-image --axiom native_crypto --axiom native_udp "${crates[@]}"
# The committed list also says why each one holds.
if ! diff <(grep -v '^    // Why: ' rattle/native_ffi/native_ffi.verdict.axioms) .tmp/proofs/native_ffi.axioms; then
	echo "The axioms changed. Read each, say why it holds, and test it in native/tests/contracts." >&2
	exit 1
fi
rattle/sandbox.sh --offline --read-proofs /proofs/native_ffi
python3 -I rattle/native_ffi/bugs.py
