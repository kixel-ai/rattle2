#!/usr/bin/env bash
# Fetches the kodecs that `rattle/kodecs_h265` and `rattle/kodecs_rtmp_wire` port into `.tmp`.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(cut -f 1 rattle/kodecs.tsv | sort -u)
kodecs=.tmp/kodecs
if [ "$(git -C "$kodecs" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$kodecs/.git" ]; then
	rm -rf "$kodecs"
	git init -q "$kodecs"
	git -C "$kodecs" fetch -q --depth 1 https://github.com/moq-dev/kodecs "$commit"
	git -C "$kodecs" checkout -q FETCH_HEAD
fi
