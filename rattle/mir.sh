#!/usr/bin/env bash
# Proves the spike with the pinned Rattle, and rewrites what `just ci` compares: its MIR, the inputs, the
# interpreter's answers and our C.
set -euo pipefail

cd "$(dirname "$0")/.."
source rattle/pin.sh
out=rattle/spike/mir
mkdir -p "$out" "$RATTLE_CACHE/home/spike"
python3 -I rattle/spike/cases.py >"$RATTLE_CACHE/home/spike/cases.txt"

rattle/sandbox.sh /ours/spike/prove.sh

for file in cases.txt shown.mir program.mir sum.txt tally.txt; do
	cp "$RATTLE_CACHE/home/spike/$file" "$out/$file"
done
cargo run -q -p mir2c -- spike::sum spike::tally <"$out/program.mir" >python/src/spike.c
