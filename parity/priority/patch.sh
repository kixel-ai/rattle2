#!/usr/bin/env bash
# Writes what both run into `.tmp/priority`: moq's own queue from the moq that `snek` gets there, and our cases without what
# Rust doesn't know.
set -euo pipefail

cd "$(dirname "$0")/../../.tmp/priority"
ours=../../rattle/moq_priority/src
# So that Cargo doesn't build what hasn't changed.
write() {
	cat >"$1.new"
	if cmp -s "$1.new" "$1"; then rm "$1.new"; else mv "$1.new" "$1"; fi
}
# The attribute is the port's too. Without it, LLVM may leave this function out of line, and moq's queue takes up to a third
# more, which would say nothing of the translation.
sed -e '/^#\[cfg(test)\]$/,/^mod tests;$/d' -e 's/^\tfn update_location(/\t#[inline(always)]\n&/' moq/rs/moq-net/src/priority.rs | write priority.rs
grep -q '^	#\[inline(always)\]$' priority.rs
sed -e '/^#!\[dialect(Rust)\]$/d' -e '/^impl Drop for Stream {$/,/^}$/d' -e '/^\t*panics_only_if { [^{}]* }$/d' \
	"$ours/cases.rt" | write cases.rs
sed -e '/^#!\[dialect(Rust)\]$/d' -e '/^use std::lang::rust::native::/d' "$ours/track.rt" | write track.rs
