#!/usr/bin/env bash
# test.sh [CRATE | handles | messages | go | swift]...
#
# Calls every C function that `snek ffi` writes for `boundary`, `lent`, `moq_wire` and `slab` from C, and every C++ one from C++. It
# makes each call that Rattle's interpreter recorded, in each form that the function has, and compares the answers. All of it runs with
# AddressSanitizer, but for Go on a Mac. `go` makes the same calls of three of them with the package that `snek ffi --lang go`
# writes, and also calls `cut`, which is written by hand. Swift replays moq_wire and slab and tests handle
# lifetimes under AddressSanitizer and ThreadSanitizer. The full run checks that every C and C++ function is called.
#
# With arguments, it runs only the named tests and skips the C and C++ coverage checks.
set -euo pipefail

crates=(boundary moq_wire slab)
known=("${crates[@]}" handles messages go swift)
for it in "$@"; do
	[[ " ${known[*]} " = *" $it "* ]] || { echo "there is no \`$it\`, only ${known[*]}" >&2 && exit 2; }
done
wanted=("$@")
[ $# != 0 ] || wanted=("${known[@]}")
# Whether one of these is wanted.
wants() {
	local it
	for it in "$@"; do [[ " ${wanted[*]} " != *" $it "* ]] || return 0; done
	return 1
}

cd "$(dirname "$0")/.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/snek-ffi.XXXXXX")
trap 'rm -rf "$out"' EXIT
# shellcheck source=snek-ffi/programs.sh
. snek-ffi/programs.sh

needed=()
! wants boundary handles go || needed+=(boundary=boundary_c)
! wants handles || needed+=(lent=lent_c)
! wants moq_wire messages go swift || needed+=(moq_wire=moq_wire_c)
! wants slab go swift || needed+=(slab=slab_c)
libraries "${needed[@]}"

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
if wants swift; then
	snek-ffi/swift/test.sh "$out" "$snek" "$writer" &
	jobs+=($!)
fi
all=()
! wants go || all+=(go)
for it in "${crates[@]}" handles messages; do ! wants "$it" || all+=("$it.c" "$it.cpp"); done
for it in "${all[@]}"; do
	case $it in go) go & ;; handles.* | messages.*) "${it%.*}" "$it" & ;; *) replay "$it" "rattle/${it%.*}" "rattle/${it%.*}/mir" & ;; esac
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1
[ $# = 0 ] || exit 0

names=$(IFS='|' && echo "${crates[*]}|lent")
all_called "^($names)_"
all_called_cpp "^($names|snek::ref(_mut)?<)" boundary.hpp lent.hpp moq_wire.hpp slab.hpp
