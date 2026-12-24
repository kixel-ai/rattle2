#!/usr/bin/env bash
# Proves rattle/native_ffi with the pinned Rattle, given the axioms in its folder, runs it, and checks that planted bugs are
# refused.
set -euo pipefail

cd "$(dirname "$0")/.."
rattle/snek.sh prove native_ffi
rattle/sandbox.sh --offline --read-proofs /proofs/native_ffi
python3 -I rattle/native_ffi/bugs.py
