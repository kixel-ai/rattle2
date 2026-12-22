#!/usr/bin/env bash
# Clones and builds the pinned Rattle in its cache folder, unless a finished build is there. It takes hours.
set -euo pipefail

cd "$(dirname "$0")/.."
source rattle/pin.sh
compiler=$RATTLE_CACHE/src/rattle/build/rattle

if [ -e "$RATTLE_CACHE/built" ]; then
	echo "$compiler"
	exit
fi

if [ ! -e "$RATTLE_CACHE/src" ]; then
	mkdir -p "$RATTLE_CACHE"
	rm -rf "$RATTLE_CACHE/clone"
	git init -q "$RATTLE_CACHE/clone"
	git -C "$RATTLE_CACHE/clone" fetch -q --depth 1 https://github.com/anthropics/rattle "$RATTLE_COMMIT"
	git -C "$RATTLE_CACHE/clone" checkout -q FETCH_HEAD
	# The sandbox can write here, so leave no Git configuration or hooks for a later command of ours to run.
	rm -rf "$RATTLE_CACHE/clone/.git"
	mv "$RATTLE_CACHE/clone" "$RATTLE_CACHE/src"
fi

# Only the downloads need the network.
rattle/sandbox.sh bash -euc '
	cd ../antt
	rustup toolchain install
	rustup target add x86_64-unknown-linux-musl
	cargo fetch --locked'
# A share of the host. Stage 1 takes up to 4 GiB per job.
cpus=$(nproc)
rattle/sandbox.sh --offline taskset -c "0-$(((cpus < 24 ? cpus : 24) - 1))" ./bootstrap.sh
touch "$RATTLE_CACHE/built"
echo "$compiler"
