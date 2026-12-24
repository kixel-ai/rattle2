#!/usr/bin/env bash
# planted.sh [MISTAKE...]
#
# Has `snek ffi` make each mistake below, one at a time, and checks that a run of test.sh sees it for the right reason, as
# ../planted.sh does for C. The same runs see nothing wrong without a mistake.
#
# `always-leaf` hangs: a call that waits keeps the GIL, which the thread that would end the wait wants. test.py stops it after
# LIMIT seconds.
set -euo pipefail

cd "$(dirname "$0")/../.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/python-planted.XXXXXX")
trap 'rm -rf "$out"' EXIT

# A mistake, the run of test.sh that sees it, and what that then says.
mistakes="
direct-swap | moq_auth | moq_auth.s calls.txt, by positions: Different
python-variant | moq_wire | moq_wire.s calls.txt, by positions: Different
loose-view | views | None and not <class 'slab.BorrowError'>
free-taken | close | AddressSanitizer: heap-use-after-free
always-leaf | waits | Timeout
"
# Its `snek ffi` has the feature `planted`, which the real one never has.
cargo build -q -p snek-ffi --example bind --features planted --message-format=json-render-diagnostics >"$out/built.json"
bind=$(jq -ers '[.[] | select(.reason == "compiler-artifact" and .executable) | .executable] | last' "$out/built.json")
cp "$bind" "$out/bind"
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
