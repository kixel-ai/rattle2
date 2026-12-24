#!/usr/bin/env bash
# run.sh [PROGRAM]
#
# Proves the relay with its executable at `-O3`, as `.tmp/proofs/native_relay`, and tests that over loopback with 1, 4 and 16
# workers at once, each in a sandbox with a network of its own. With PROGRAM, it only tests that one, which may keep its rights.
set -euo pipefail

cd "$(dirname "$0")/../.."
if (($#)); then
	program=$(realpath "$1") rights=--keeps-rights
else
	rattle/snek.sh prove --o3 native_relay
	program=$PWD/.tmp/proofs/native_relay rights=--gives-rights-up
fi
tests=()
for workers in 1 4 16; do
	timeout 300 rattle/sandbox.sh --offline --ro-bind "$program" /relay python3 -I /ours/native_relay/test.py /relay "$rights" "$workers" &
	tests+=($!)
done
is_good=1
for it in "${tests[@]}"; do wait "$it" || is_good=0; done
((is_good))
