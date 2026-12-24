#!/usr/bin/env bash
# Gets the moq whose priority queue `rattle/moq_priority` ports into `.tmp/priority`, and writes there what both run: our
# cases, and our stand-ins for `kio` and `slab`, without what Rust doesn't know.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.priority)
moq=.tmp/priority/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
# Once with the real crates, and once with our stand-ins, so that `crate` is another module in each.
for file in cases kio slab track; do
	sed -e '/^#!\[dialect(Rust)\]$/d' "rattle/moq_priority/src/$file.rt" >".tmp/priority/$file.new"
	# So that Cargo doesn't build what hasn't changed.
	if cmp -s .tmp/priority/$file.{new,rs}; then rm ".tmp/priority/$file.new"; else mv .tmp/priority/$file.{new,rs}; fi
done
sed -e 's/\bcrate::/super::/; s/^use slab::Slab;$/use super::{kio, slab::Slab};/' \
	-e '/^#\[cfg(test)\]$/,/^mod tests;$/d' "$moq/rs/moq-net/src/priority.rs" >.tmp/priority/priority.new
if cmp -s .tmp/priority/priority.{new,rs}; then rm .tmp/priority/priority.new; else mv .tmp/priority/priority.{new,rs}; fi
