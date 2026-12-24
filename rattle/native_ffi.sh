#!/usr/bin/env bash
# Proves rattle/native_ffi with the pinned Rattle, given the axioms in its folder, and runs it.
set -euo pipefail

cd "$(dirname "$0")/.."
rattle/snek.sh prove native_ffi
rattle/sandbox.sh --offline --read-proofs /proofs/native_ffi
