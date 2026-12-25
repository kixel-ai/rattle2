#!/usr/bin/env bash
# measure.sh
#
# Measures the calls of docs/snek-ffi.md's table through what `snek ffi` writes and through rust2's Python, in one process and in turn,
# and then the former without a GIL. Nothing here fails on a number.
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
export PROFILE=release
crates=(moq_auth moq_mux_core moq_wire slab)
{
	for abi in abi3 abi3t; do snek-ffi/python/build.sh "$out/$abi" "$abi" "${crates[@]}"; done
	# As build.sh has it for the others.
	CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 ffi/build.sh "$out/rust2"
	cc -O1 -fno-builtin -shared -fPIC ffi/copies.c -o "$out/copies.so"
} >&2
export PYTHONPATH=$out/abi3:$out/rust2/ffi/python
LD_PRELOAD=$out/copies.so "$pythons/newest/bin/python3" snek-ffi/python/measure.py count
echo
"$pythons/newest/bin/python3" snek-ffi/python/measure.py time
echo
PYTHONPATH=$out/abi3t "$pythons/free-threaded/bin/python3" snek-ffi/python/measure.py time
