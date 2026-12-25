#!/usr/bin/env bash
# example.sh NAME OUT [CARGO_ARGUMENTS...]
#
# Builds an example of `snek-ffi` to the new file OUT. Cargo has one path for it, whatever its features, so only one run does this
# at a time. One with planted mistakes has a target directory of its own, as other commands build the right one without this lock.
set -euo pipefail

name=$1 out=$(realpath "$2")
shift 2
cd "$(dirname "$0")/.."
mkdir -p .tmp
[[ " $* " != *planted* ]] || set -- "$@" --target-dir "$PWD/.tmp/target-planted"
exec 9>.tmp/snek-ffi.lock
flock 9
program=$(cargo build -q -p snek-ffi --example "$name" "$@" --message-format=json-render-diagnostics |
	jq -ers '[.[] | select(.reason == "compiler-artifact" and .executable) | .executable] | last')
cp "$program" "$out"
