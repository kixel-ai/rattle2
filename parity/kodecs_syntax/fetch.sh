#!/usr/bin/env bash
# fetch.sh [conformance]
#
# Fetches the kodecs that `rattle/kodecs_h264` and `rattle/opus_range` port into `.tmp`, and with `conformance` the streams of
# ITU-T H.264.1 that its decoder is tested with.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins kodecs.syntax)
kodecs=.tmp/kodecs-syntax
if [ "$(git -C "$kodecs" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$kodecs/.git" ]; then
	rm -rf "$kodecs"
	git init -q "$kodecs"
	git -C "$kodecs" fetch -q --depth 1 https://github.com/moq-dev/kodecs "$commit"
	git -C "$kodecs" checkout -q FETCH_HEAD
fi
if [ "${1:-}" = conformance ]; then
	# kodecs checks the hash of each, and keeps them for its own tests.
	(cd "$kodecs" && grep '^h264-' inputs.txt | nix develop --command just fetch -)
	python3 -I parity/kodecs_syntax/streams.py "$kodecs" "${XDG_CACHE_HOME:-$HOME/.cache}/kodecs"
fi
