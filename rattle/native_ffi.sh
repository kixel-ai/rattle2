#!/usr/bin/env bash
# Proves rattle/native_ffi with the pinned Rattle, links it with its foreign code, compares the axioms of its verdict with
# the committed ones, and runs it.
set -euo pipefail

cd "$(dirname "$0")/.."
crates=(rattle/{rangemap,kuic_base,kuic_fields,kuic_packet,native_crypto,native_udp,native_ffi})
rattle/prove.sh --foreign "${crates[@]}"
# The program is only added to this file below, so nothing of Rattle runs outside its sandbox.
cargo build --release --manifest-path native/image/Cargo.toml --target-dir .tmp/native
rattle/prove.sh --image .tmp/native/release/native-image --axiom native_crypto --axiom native_udp "${crates[@]}" >/dev/null
# The committed list also says why each one holds.
if ! diff <(grep -v '^    // Why: ' rattle/native_ffi/native_ffi.verdict.axioms) .tmp/proofs/native_ffi.axioms; then
	echo "The axioms changed. Read each, say why it holds, and test it in native/tests/contracts." >&2
	exit 1
fi
rattle/sandbox.sh --offline --read-proofs /proofs/native_ffi
