#!/usr/bin/env bash
# run.sh [PROGRAM]
#
# Proves the relay with its executable at `-O3`, as `.tmp/proofs/native_relay`, and tests that over loopback with 1, 4 and 16
# workers at once, each in a sandbox with a network of its own. With PROGRAM, it only tests that one.
set -euo pipefail

cd "$(dirname "$0")/../.."
if (($#)); then
	program=$(realpath "$1")
else
	mapfile -t crates < <(rattle/native_relay/crates.sh)
	rattle/snek.sh prove --o3 "${crates[@]}"
	program=$PWD/.tmp/proofs/native_relay
fi
tests=()
for workers in 1 4 16; do
	timeout 300 rattle/sandbox.sh --offline --ro-bind "$program" /relay python3 -I /ours/native_relay/test.py /relay "$workers" &
	tests+=($!)
done
is_good=1
for it in "${tests[@]}"; do wait "$it" || is_good=0; done
((is_good))
