#!/usr/bin/env bash
# toolchain.sh [--build]
#
# Sets up the pinned Rattle in its cache folder, unless it is there: Anthropic's source, and a compiler that somebody
# else built from it, which has to have the hash of our own build. With --build, builds the compiler from the source
# again, which takes hours, and holds it to the same hash.
set -euo pipefail

cd "$(dirname "$0")/.."
source rattle/pin.sh

# The sandbox can write to the checkout, so it also reads it: a link planted there leads nowhere.
check() {
	rattle/sandbox.sh --offline sha256sum --check "$@" <<<"$RATTLE_SHA256  build/rattle"
}

if [ "${1:-}" != --build ] && [ -e "$RATTLE_CACHE/src" ] && check --status; then
	exit
fi

# Nothing in the sandbox sees this folder until it is complete.
clone=$RATTLE_CACHE/clone
rm -rf "$clone"
git init -q "$clone"
git -C "$clone" fetch -q --depth 1 https://github.com/anthropics/rattle "$RATTLE_COMMIT"
git -C "$clone" checkout -q FETCH_HEAD
# Leave no Git configuration or hooks that the sandbox could change for a later command of ours to run.
rm -rf "$clone/.git"

if [ "${1:-}" != --build ]; then
	mkdir "$clone/rattle/build"
	curl --proto '=https' --fail --silent --show-error --location --output "$clone/rattle/build/rattle" "$RATTLE_URL"
	sha256sum --check <<<"$RATTLE_SHA256  $clone/rattle/build/rattle"
	chmod +x "$clone/rattle/build/rattle"
fi
rm -rf "$RATTLE_CACHE/src"
mv "$clone" "$RATTLE_CACHE/src"

if [ "${1:-}" = --build ]; then
	# Only the downloads need the network.
	rattle/sandbox.sh bash -euc '
		cd ../antt
		rustup toolchain install
		rustup target add x86_64-unknown-linux-musl
		cargo fetch --locked'
	# A share of the host. Stage 1 takes up to 4 GiB per job.
	cpus=$(nproc)
	rattle/sandbox.sh --offline taskset -c "0-$(((cpus < 24 ? cpus : 24) - 1))" ./bootstrap.sh
	check
fi
