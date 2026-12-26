#!/usr/bin/env bash
# bootstrap.sh
#
# Builds the compiler of the pinned Rattle from Anthropic's source, which takes hours, holds it to the pinned hash, and puts
# both in the cache folder. `snek toolchain` gets the same compiler from our bundle instead.
set -euo pipefail

cd "$(dirname "$0")/.."
pins=$(rattle/snek.sh pins)
eval "$pins"

# Each run has a folder of its own, so none can disturb another. What it finishes never changes. It moves into its place
# complete, and the sandbox can only read it.
mkdir -p "$RATTLE_CACHE"
work=$(mktemp -d "$RATTLE_CACHE/work.XXXXXX")
trap 'rm -rf "$work"' EXIT

new=$work/new
git init -q "$new"
git -C "$new" fetch -q --depth 1 https://github.com/anthropics/rattle "$RATTLE_COMMIT"
git -C "$new" checkout -q FETCH_HEAD
rm -rf "$new/.git"

compiler=$new/rattle/build/rattle
# Rattle's code can write to this copy, so we take only the compiler from it, through a pipe.
cp -r "$new" "$work/build"
# Only the downloads need the network.
rattle/sandbox.sh --build "$work/build" /ours/fetch.sh
# A share of the host. Stage 1 takes up to 4 GiB per job.
cpus=$(nproc)
rattle/sandbox.sh --offline --build "$work/build" \
	taskset -c "0-$(((cpus < 24 ? cpus : 24) - 1))" ./bootstrap.sh
mkdir "$new/rattle/build"
rattle/sandbox.sh --offline --build "$work/build" cat build/rattle >"$compiler"
sha256sum --check <<<"$RATTLE_SHA256  $compiler"
chmod +x "$compiler"

[ -e "$RATTLE_CACHE/src" ] || mv -T "$new" "$RATTLE_CACHE/src"
