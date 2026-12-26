#!/usr/bin/env bash
# test.sh
#
# Calls every C function that `snek ffi` writes for `boundary`, `lent`, `moq_wire` and `slab` from C, and every C++ one from C++. It
# makes each call that Rattle's interpreter recorded, in each form that the function has, and compares the answers. All of it runs with
# AddressSanitizer, but for Go on a Mac. `go` makes the same calls of three of them with the package that `snek ffi --lang go`
# writes. Swift replays moq_wire and slab, and tests handle lifetimes under both sanitizers. Go also calls `cut`, which is written by hand. It also checks that they call every function.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/snek-ffi.XXXXXX")
trap 'rm -rf "$out"' EXIT
# shellcheck source=snek-ffi/programs.sh
. snek-ffi/programs.sh

crates=(boundary moq_wire slab)
libraries boundary=boundary_c lent=lent_c moq_wire=moq_wire_c slab=slab_c

# Handles, borrows and threads, as no recorded call has them. It ignores what refused calls return.
handles() {
	program "$1" "snek-ffi/replay/$1" -Wno-unused-result
	run "$1"
}
messages() {
	program "$1" "snek-ffi/replay/$1"
	run "$1"
}
go() {
	mkdir "$out/go"
	cp -r snek-ffi/go/. "$out/go"
	# Its library is one file, which cgo compiles with the package.
	snek-ffi/example.sh bind "$out/bind"
	"$out/bind" snek-ffi/cut go "$out/go/by_hand"
	cp snek-ffi/cut/cut.c "$out/go/by_hand/go/cut/"
	go_agrees "${crates[@]/#/rattle/}"
}

jobs=()
snek-ffi/swift/test.sh "$out" "$snek" "$writer" &
jobs+=($!)
all=(go)
for it in "${crates[@]}" handles messages; do all+=("$it.c" "$it.cpp"); done
for it in "${all[@]}"; do
	case $it in go) go & ;; handles.* | messages.*) "${it%.*}" "$it" & ;; *) replay "$it" "rattle/${it%.*}" "rattle/${it%.*}/mir" & ;; esac
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1

names=$(IFS='|' && echo "${crates[*]}|lent")
all_called "^($names)_"
all_called_cpp "^($names|snek::ref(_mut)?<)" boundary.hpp lent.hpp moq_wire.hpp slab.hpp
