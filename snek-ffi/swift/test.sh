#!/usr/bin/env bash
# Called by test.sh, which has built the shared libraries, snek and replay.
# Check a separate Swift client, so private initializers and pointers stay private.
set -euo pipefail
out=$1
snek=$2
writer=$3

for name in slab moq_wire; do
	dir=$out/$name-swift
	"$snek" ffi "$name" --lang swift --out "$dir"
	"$writer" --swift "rattle/$name" >"$dir/replay.swift"
done
# ThreadSanitizer instruments the Swift client and binding. LLVM can only
# instrument the C library with AddressSanitizer, which cannot coexist with it.
nix develop .#llvm --command "$snek" c slab_c --level 1 --out "$out/plain-slab"
if [ "$(uname)" = Darwin ]; then
	exec snek-ffi/swift/run.sh "$out"
fi
exec nix develop .#swift --command snek-ffi/swift/run.sh "$out"
