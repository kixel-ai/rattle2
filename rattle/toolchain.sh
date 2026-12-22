#!/usr/bin/env bash
# toolchain.sh [--build]
#
# Sets up the pinned Rattle in its cache folder, unless it is there: Anthropic's source, and a compiler that somebody
# else built from it, which has to have the hash of our own build. With --build, builds the compiler again instead,
# which takes hours, and holds it to the same hash.
set -euo pipefail

cd "$(dirname "$0")/.."
source rattle/pin.sh

# A finished checkout never changes. It moves here complete, and the sandbox can only read it.
if [ "${1:-}" != --build ] && [ -e "$RATTLE_CACHE/src" ]; then
	exit
fi

# Each run has a folder of its own, so none can disturb another.
mkdir -p "$RATTLE_CACHE"
work=$(mktemp -d "$RATTLE_CACHE/work.XXXXXX")
trap 'rm -rf "$work"' EXIT
new=$work/new
git init -q "$new"
git -C "$new" fetch -q --depth 1 https://github.com/anthropics/rattle "$RATTLE_COMMIT"
git -C "$new" checkout -q FETCH_HEAD
rm -rf "$new/.git"

compiler=$new/rattle/build/rattle
if [ "${1:-}" = --build ]; then
	# Rattle's code can write to this copy, so we take only the compiler from it, through a pipe.
	cp -r "$new" "$work/build"
	# Only the downloads need the network.
	rattle/sandbox.sh --build "$work/build" bash -euc '
		cd ../antt
		rustup toolchain install
		rustup target add x86_64-unknown-linux-musl
		cargo fetch --locked'
	# A share of the host. Stage 1 takes up to 4 GiB per job.
	cpus=$(nproc)
	rattle/sandbox.sh --offline --build "$work/build" \
		taskset -c "0-$(((cpus < 24 ? cpus : 24) - 1))" ./bootstrap.sh
	mkdir "$new/rattle/build"
	rattle/sandbox.sh --offline --build "$work/build" cat build/rattle >"$compiler"
else
	mkdir "$new/rattle/build"
	curl --proto '=https' --fail --silent --show-error --location --output "$compiler" "$RATTLE_URL"
fi
sha256sum --check <<<"$RATTLE_SHA256  $compiler"
chmod +x "$compiler"

# One that is already there is the same, and something may be using it.
[ -e "$RATTLE_CACHE/src" ] || mv -T "$new" "$RATTLE_CACHE/src"
