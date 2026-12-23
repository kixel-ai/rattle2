#!/usr/bin/env bash
# Proves rattle/native_ffi with the pinned Rattle, links it with its foreign code, checks the axioms, and runs it.
set -euo pipefail

cd "$(dirname "$0")/.."
crates=(rattle/{rangemap,kuic_base,kuic_fields,kuic_packet,native_crypto,native_udp,native_ffi})
rattle/prove.sh --foreign "${crates[@]}"
cargo build --release --manifest-path native/image/Cargo.toml --target-dir .tmp/native
rattle/prove.sh --image .tmp/native/release/native-image --axiom native_crypto --axiom native_udp "${crates[@]}"
rattle/sandbox.sh --offline --read-proofs /proofs/native_ffi
