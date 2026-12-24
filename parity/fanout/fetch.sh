#!/usr/bin/env bash
# Fetches the moq that we compare `rattle/fanout` with into `.tmp`, and the ring of https://github.com/moq-dev/moq/pull/13172, which was never merged.
set -euo pipefail

cd "$(dirname "$0")/../.."
main=$(rattle/snek.sh pins moq.fanout)
ring=$(rattle/snek.sh pins moq.ring)
moq=.tmp/fanout/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$main" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$main"
	git -C "$moq" checkout -q FETCH_HEAD
fi
if [ ! -s .tmp/fanout/ring.rs ]; then
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$ring"
	git -C "$moq" show "$ring:rs/moq-net/src/model/track/ring.rs" >.tmp/fanout/ring.rs.new
	mv .tmp/fanout/ring.rs.new .tmp/fanout/ring.rs
fi
