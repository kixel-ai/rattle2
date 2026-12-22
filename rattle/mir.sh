#!/usr/bin/env bash
# Proves the spike with the pinned Rattle, and rewrites what `just ci` compares: its MIR, the inputs, the
# interpreter's answers and our C.
set -euo pipefail

cd "$(dirname "$0")/.."
out=rattle/spike/mir
mkdir -p "$out"
python3 -I rattle/spike/cases.py >"$out/cases.txt"

# Only the downloads need the network.
rattle/sandbox.sh bash -c 'cd /ours && bazel build --nobuild //spike //mirtext'
# The sandbox could plant links in its folders, so we never open a file there. The results come through a pipe, and
# go only to files with these names.
rattle/sandbox.sh --offline /ours/spike/prove.sh <"$out/cases.txt" | awk -v out="$out" '
	/^== / { file = ""; if ($2 ~ /^(shown|program)\.mir$|^(sum|tally)\.txt$/) file = out "/" $2; next }
	file { print > file }'
cargo run -q -p mir2c -- spike::sum spike::tally <"$out/program.mir" >python/src/spike.c
