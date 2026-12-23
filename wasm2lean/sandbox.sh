#!/usr/bin/env bash
# sandbox.sh [--build FOLDER] WORK_OR_COMMAND...
#
# sandbox.sh WORK COMMAND... runs a command on the pinned wasm2lean, whose repository is code we don't trust. It sees the
# Nix store, wasm2lean, Lean and rattle/varint/mir (all read-only) and WORK at /work, which it can write to. It has no
# network, none of our environment and nothing of our home directory. sandbox.sh --build FOLDER COMMAND... has only the
# wasm2lean in that folder, and can write to it.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=wasm2lean/pin.sh
source "$repo/wasm2lean/pin.sh"

if [ "$1" = --build ]; then
	folders=(--bind "$2/src" /wasm2lean --ro-bind "$2/lean" /lean)
	shift 2
else
	folders=(--ro-bind "$WASM2LEAN_CACHE/src" /wasm2lean --ro-bind "$WASM2LEAN_CACHE/lean" /lean)
	folders+=(--ro-bind "$repo/rattle/varint/mir" /answers --bind "$1" /work --chdir /work)
	shift
fi

root=$(nix build --no-link --print-out-paths "$repo#rattle-root")
exec bwrap --unshare-all --die-with-parent --new-session --clearenv \
	--setenv PATH /lean/bin:/usr/bin --setenv HOME /tmp --setenv LANG C.UTF-8 --setenv PYTHONPATH /wasm2lean \
	--setenv PYTHONDONTWRITEBYTECODE 1 --setenv LEAN_BIN /lean/bin --setenv LEAN_PATH /wasm2lean/lean/.lake/build/lib/lean:/work \
	--ro-bind /nix/store /nix/store --ro-bind "$root/usr" /usr --symlink usr/bin /bin --symlink usr/lib /lib \
	--symlink usr/lib64 /lib64 --proc /proc --dev /dev --tmpfs /tmp "${folders[@]}" "$@"
