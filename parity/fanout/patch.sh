#!/usr/bin/env bash
# Gets the ring of https://github.com/moq-dev/moq/pull/13172, which was never merged, beside the moq that `snek` gets into
# `.tmp/fanout`. We compare `rattle/fanout` with both.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/fanout/moq
ring=$(rattle/snek.sh pins moq.ring)
if [ "$(cat .tmp/fanout/ring.pin 2>/dev/null)" = "$ring" ]; then exit; fi
git -C "$moq" fetch -q --depth 1 origin "$ring"
git -C "$moq" show "$ring:rs/moq-net/src/model/track/ring.rs" >.tmp/fanout/ring.rs.new
mv .tmp/fanout/ring.rs.new .tmp/fanout/ring.rs
echo "$ring" >.tmp/fanout/ring.pin
