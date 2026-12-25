#!/usr/bin/env bash
# planted.sh [MISTAKE...]
#
# Has `snek ffi` make each mistake below, one at a time, and checks that a run of test.sh sees it for the right reason, as
# ../planted.sh does for C. The same runs see nothing wrong without a mistake.
#
# `always-leaf` hangs: a call that waits keeps the GIL, which the thread that would end the wait wants. test.py stops it after
# LIMIT seconds. The others without `python-` are in what every binding calls Rust with.
set -euo pipefail

cd "$(dirname "$0")/../.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/python-planted.XXXXXX")
trap 'rm -rf "$out"' EXIT

# A mistake, the run of test.sh that sees it, and what that then says.
mistakes="
python-argument-swap | slab | of slab.s calls.txt: this isn.t so
python-variant | moq_wire | of moq_wire.s calls.txt: this isn.t so
silent-copy | stays | 1 of these were large, not 0
used-after-move | moves | AddressSanitizer: heap-use-after-free
python-freed-twice | moves | AddressSanitizer: heap-use-after-free
python-lender-lost | borrows | a borrow is invalid
lent-forever | borrows | None and not <class 'boundary.BorrowError'>
always-leaf | waits | Timeout
"
# Its `snek ffi` has the feature `planted`, which the real one never has.
snek-ffi/example.sh bind "$out/bind" --features planted
export BIND=$out/bind LIMIT=10

wanted=$(awk -F'|' -v only=" $* " 'NF == 3 { gsub(/^ +| +$/, "", $1); if (only == "  " || index(only, " " $1 " ")) print }' OFS='|' <<<"$mistakes")
awk -F'|' '{ print $2 }' <<<"$wanted" | sort -u | xargs snek-ffi/python/test.sh >"$out/right" 2>&1 || { cat "$out/right" >&2 && exit 1; }
failed=0
while IFS='|' read -r mistake run message; do
	read -r run <<<"$run"
	read -r message <<<"$message"
	if MIR2RS_PLANTED=$mistake snek-ffi/python/test.sh "$run" >"$out/$mistake" 2>&1 </dev/null || ! grep -q -- "$message" "$out/$mistake"; then
		echo "no test sees $mistake, or for another reason than '$message':" >&2
		tail -40 "$out/$mistake" >&2
		failed=1
	else
		echo "seen: $mistake"
	fi
done <<<"$wanted"
exit "$failed"
