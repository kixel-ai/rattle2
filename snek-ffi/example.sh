#!/usr/bin/env bash
# example.sh NAME OUT
#
# Writes an example of `snek-ffi` to OUT: a copy of what SNEK_FFI_REPLAY or SNEK_FFI_BIND names, or else what Cargo builds. Cargo has
# one path for it, so only one run builds at a time.
set -euo pipefail

name=$1 out=$(realpath "$(dirname "$2")")/$(basename "$2")
case $name in
replay) program=${SNEK_FFI_REPLAY:-} ;;
bind) program=${SNEK_FFI_BIND:-} ;;
*) program= ;;
esac
if [ -n "$program" ]; then
	if [ ! -f "$program" ] || [ ! -x "$program" ]; then
		echo "$name is not an executable file: $program" >&2
		exit 1
	fi
	exec cp "$program" "$out"
fi

cd "$(dirname "$0")/.."
mkdir -p .tmp
exec 9>.tmp/snek-ffi.lock
flock 9
program=$(cargo build -q -p snek-ffi --example "$name" --message-format=json-render-diagnostics |
	jq -ers '[.[] | select(.reason == "compiler-artifact" and .executable) | .executable] | last')
cp "$program" "$out"
