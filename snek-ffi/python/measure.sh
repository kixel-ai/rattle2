#!/usr/bin/env bash
# measure.sh
#
# Measures the calls of docs/snek-ffi.md's table through what `snek ffi`
# writes, in one process and then without a GIL. Nothing here fails on a number.
set -euo pipefail

cd "$(dirname "$0")/../.."
mkdir -p .tmp
exec 9>.tmp/python-ffi.lock
flock 9
out=$PWD/.tmp/python-ffi
trap 'rm -rf "$out"' EXIT
rm -rf "$out"
mkdir -p "$out"/{abi3,abi3t}

pythons=$(nix build --no-link --print-out-paths "$PWD#pythons")
{
	for abi in abi3 abi3t; do snek-ffi/python/build.sh "$out/$abi" "$abi" ffi; done
	cc -O1 -fno-builtin -shared -fPIC ffi/copies.c -o "$out/copies.so"
} >&2
export PYTHONPATH=$out/abi3
LD_PRELOAD=$out/copies.so "$pythons/newest/bin/python3" snek-ffi/python/measure.py count
echo
"$pythons/newest/bin/python3" snek-ffi/python/measure.py time
echo
PYTHONPATH="$out/abi3t" "$pythons/free-threaded/bin/python3" snek-ffi/python/measure.py time
