#!/usr/bin/env bash
# run.sh
#
# How long the schedule, the ledger and the plan in Rattle take for 500 crates, as Rust at `opt-level = 1` and as Rattle's own executable.
# Each line has a name, the least microseconds to read what it is told, and the least to read and decide it.
# `plan` also has what `ledger` has.
set -euo pipefail

cd "$(dirname "$0")/../.."
rattle/snek.sh prove --unproved rattle/{sha256,snek_key,snek_ledger,snek_plan,snek_schedule,snek_bench}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
echo "Rust"
SNEK_SCALE=$work cargo test -q -p parity --test scale -- --nocapture | grep -E '^(steps|claims|inputs|ledger|plan|schedule)'
echo "Rattle"
for folder in "$work"/*; do
	name=${folder##*/}
	rattle/sandbox.sh --offline --read-proofs --ro-bind "$folder" /told /proofs/snek_bench-unproved "$name" 15 /told/read /told/all
done
