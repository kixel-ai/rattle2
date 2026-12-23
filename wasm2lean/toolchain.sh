#!/usr/bin/env bash
# toolchain.sh
#
# Sets up the pinned wasm2lean and Lean in their cache folder, unless they are there. Takes a minute, and 4 GB.
set -euo pipefail

cd "$(dirname "$0")/.."
source wasm2lean/pin.sh
if [ -e "$WASM2LEAN_CACHE" ]; then exit; fi

mkdir -p "$(dirname "$WASM2LEAN_CACHE")"
# It moves into its place complete, so no run sees half of one.
work=$(mktemp -d "$WASM2LEAN_CACHE.XXXXXX")
trap 'rm -rf "$work"' EXIT

name=lean-$LEAN_VERSION-linux
curl -sSfL -o "$work/$name.tar.zst" "https://github.com/leanprover/lean4/releases/download/v$LEAN_VERSION/$name.tar.zst"
sha256sum --check <<<"$LEAN_SHA256  $work/$name.tar.zst"
mkdir "$work/new"
tar --extract --zstd --file "$work/$name.tar.zst" --directory "$work"
mv "$work/$name" "$work/new/lean"

git init -q "$work/new/src"
git -C "$work/new/src" fetch -q --depth 1 https://github.com/ANRGUSC/wasm2lean "$WASM2LEAN_COMMIT"
# No link, which could lead out of the folder.
git -C "$work/new/src" -c core.symlinks=false checkout -q FETCH_HEAD
rm -rf "$work/new/src/.git"
[ "$(cat "$work/new/src/lean/lean-toolchain")" = "leanprover/lean4:v$LEAN_VERSION" ]

wasm2lean/sandbox.sh --build "$work/new" bash -c 'cd /wasm2lean/lean && lake build Wasm2Lean'
[ -e "$WASM2LEAN_CACHE" ] || mv -T "$work/new" "$WASM2LEAN_CACHE"
