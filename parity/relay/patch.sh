#!/usr/bin/env bash
# Has the live groups of the tracks of https://github.com/moq-dev/moq/pull/13172, which was never merged, go through
# `moq-net/designs.rs`. `snek` gets it into `.tmp/relay`. Nothing here ever goes to moq.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/relay/moq
# So that Cargo doesn't build what hasn't changed.
if ! git -C "$moq" diff | cmp -s - parity/relay/moq.patch; then
	git -C "$moq" checkout -q -f HEAD
	git -C "$moq" apply "$PWD/parity/relay/moq.patch"
fi
