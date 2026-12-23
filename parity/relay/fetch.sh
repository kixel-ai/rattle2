#!/usr/bin/env bash
# Fetches https://github.com/moq-dev/moq/pull/13172, which was never merged, into `.tmp`, and has the live groups of its tracks go
# through `moq-net/designs.rs`. Nothing here ever goes to moq.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=8796a78f1ad94fdacd1817bf2b73fed601f8d205
moq=.tmp/relay/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
# So that Cargo doesn't build what hasn't changed.
if ! git -C "$moq" diff | cmp -s - parity/relay/moq.patch; then
	git -C "$moq" checkout -q -f HEAD
	git -C "$moq" apply "$PWD/parity/relay/moq.patch"
fi
