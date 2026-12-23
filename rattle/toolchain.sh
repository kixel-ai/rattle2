#!/usr/bin/env bash
# toolchain.sh [--build | --rebuild]
#
# Sets up the pinned Rattle in its cache folder, unless it is there: its source, and our bundle of the compiler and its
# proven standard library, which has to have the pinned hash. With --build, builds the compiler from source instead,
# which takes hours, and holds it to its own hash. --rebuild does too, but starts from Anthropic's compiler, which takes
# minutes. Both have to give the same file.
set -euo pipefail

cd "$(dirname "$0")/.."
source rattle/pin.sh

build=${1:-}
case $build in
'' | --build | --rebuild) ;;
*) echo "error: unknown option $build" >&2 && exit 1 ;;
esac
if [ ! "$build" ] && [ -e "$RATTLE_CACHE/src" ] && [ -e "$STDLIB" ]; then
	exit
fi

# Each run has a folder of its own, so none can disturb another. What it finishes never changes. It moves into its place
# complete, and the sandbox can only read it.
mkdir -p "$RATTLE_CACHE"
work=$(mktemp -d "$RATTLE_CACHE/work.XXXXXX")
trap 'rm -rf "$work"' EXIT

if [ ! "$build" ] && [ ! -e "$STDLIB" ]; then
	gh release download "$STDLIB_RELEASE" --repo "$STDLIB_REPOSITORY" --pattern stdlib.tar.zst --dir "$work"
	sha256sum --check <<<"$STDLIB_SHA256  $work/stdlib.tar.zst"
	tar --extract --zstd --file "$work/stdlib.tar.zst" --directory "$work" stdlib
	# One that is already there is the same, and something may be using it.
	[ -e "$STDLIB" ] || mv -T "$work/stdlib" "$STDLIB"
fi
if [ ! "$build" ] && [ -e "$RATTLE_CACHE/src" ]; then
	exit
fi

new=$work/new
git init -q "$new"
git -C "$new" fetch -q --depth 1 "https://github.com/$RATTLE_REPOSITORY" "$RATTLE_COMMIT"
git -C "$new" checkout -q FETCH_HEAD
rm -rf "$new/.git"

compiler=$new/rattle/build/rattle
if [ "$build" ]; then
	# Rattle's code can write to this copy, so we take only the compiler from it, through a pipe.
	cp -r "$new" "$work/build"
	given=()
	if [ "$build" = --rebuild ]; then
		RATTLE_PIN=upstream rattle/toolchain.sh
		# shellcheck disable=SC2016 # The inner Bash expands it.
		cp "$(RATTLE_PIN=upstream bash -c 'source rattle/pin.sh && echo "$STDLIB"')/rattle" "$work/build/rattle/given"
		given=(given)
	fi
	# Only the downloads need the network.
	rattle/sandbox.sh --build "$work/build" /ours/fetch.sh
	# A share of the host. Stage 1 takes up to 4 GiB per job.
	cpus=$(nproc)
	rattle/sandbox.sh --offline --build "$work/build" \
		taskset -c "0-$(((cpus < 24 ? cpus : 24) - 1))" ./bootstrap.sh "${given[@]}"
	mkdir "$new/rattle/build"
	rattle/sandbox.sh --offline --build "$work/build" cat build/rattle >"$compiler"
else
	mkdir "$new/rattle/build"
	cp "$STDLIB/rattle" "$compiler"
fi
sha256sum --check <<<"$RATTLE_SHA256  $compiler"
chmod +x "$compiler"

[ -e "$RATTLE_CACHE/src" ] || mv -T "$new" "$RATTLE_CACHE/src"
