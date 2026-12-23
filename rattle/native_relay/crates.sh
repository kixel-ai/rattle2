#!/usr/bin/env bash
# Prints the folders of the crates that `native_relay` is proved with, in order, and then its own.
set -euo pipefail

cd "$(dirname "$0")/.."
printf "$PWD/%s\n" slab worker rangemap track_parts moq_track kio paths kixel_net kixel_route kixel_relay moq_coding moq_ietf moq_lite \
	native_relay/shard native_relay
