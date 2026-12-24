#!/usr/bin/env bash
# interpret.sh SLICE FUNCTION CASES
#
# Runs in the sandbox. Prints what Rattle's interpreter answers on each line of CASES. SLICE is what `mirtext slice` wrote for
# that function. A step sees only these files, so that it runs again only for an edit that the function reaches.
set -euo pipefail

cd /proofs
work=$(mktemp -d)
# An interpreter uses one core, and no case sees another. Some take far longer than others. Descriptor 5 has a byte for each
# core of the host, which all functions that run at once share, and each interpreter takes one while it runs.
split -n l/32 "$3" "$work/part."
# shellcheck disable=SC2016 # The inner Bash expands it.
printf '%s\0' "$work"/part.?? | xargs -0 -n 1 -P "$(nproc)" bash -euc '
	read -rN 1 -u 5 _
	trap "printf . >&5" EXIT
	./interpret "$0" "$1" 1 <"$2" >"$2.answers" 5<&-' "$1" "$2"
cat "$work"/part.??.answers
