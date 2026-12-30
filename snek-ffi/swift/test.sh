#!/usr/bin/env bash
# Called by test.sh, which has built the shared libraries, snek and replay.
# Check a separate Swift client, so private initializers and pointers stay private.
set -euo pipefail
out=$1
snek=$2
writer=$3

build() {
	local name=$1
	"$snek" ffi "$name" --lang swift --out "$out/$name-swift"
	if [ "$name" != kept ]; then
		"$writer" --swift "rattle/$name" >"$out/$name-swift/replay.swift"
	fi
	# ThreadSanitizer instruments the Swift client and binding. LLVM can only
	# instrument the C library with AddressSanitizer, which cannot coexist with it.
	if [ "$name" != moq_wire ]; then
		nix/with-llvm.sh "$snek" c "${name}_c" --level 1 --out "$out/plain-$name"
	fi
}

jobs=() failed=0
for name in slab moq_wire kept; do
	build "$name" &
	jobs+=($!)
done
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1

if [ "$(uname)" = Darwin ]; then
	exec snek-ffi/swift/run.sh "$out"
fi
exec nix develop .#swift --command snek-ffi/swift/run.sh "$out"
