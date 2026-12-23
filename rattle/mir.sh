#!/usr/bin/env bash
# mir.sh FOLDER
#
# Proves the spike with the pinned Rattle, and writes to the folder what `just ci` compares: its MIR, the inputs and the
# interpreter's answers.
set -euo pipefail

mkdir -p "$1"
out=$(realpath "$1")
cd "$(dirname "$0")/.."
python3 -I rattle/spike/cases.py >"$out/cases.txt"

rattle/prove.sh --executable rattle/spike
rattle/sandbox.sh --offline --proofs python3 -I /ours/steps.py mirtext
# The sandbox could plant links in its folders, so we never open a file there. The results come through a pipe, and
# go only to files with these names.
rattle/sandbox.sh --offline --proofs /ours/spike/print.sh <"$out/cases.txt" | awk -v out="$out" '
	/^== / { file = ""; if ($2 ~ /^(shown|program)\.mir$|^(sum|tally)\.txt$/) file = out "/" $2; next }
	file { print > file }'
