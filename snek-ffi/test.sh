#!/usr/bin/env bash
# test.sh [CRATE | async | handles | messages | go | swift]...
#
# Calls every C function that `snek ffi` writes for `boundary`, `lent`, `moq_wire` and `slab` from C, and every C++ one from C++. It
# makes each call that Rattle's interpreter recorded, in each form that the function has, and compares the answers. All of it runs with
# AddressSanitizer, but for Go on a Mac. `go` makes the same calls of three of them with the package that `snek ffi --lang go`
# writes, and also calls `lent`, `kept`, and `cut`, which is written by hand. Swift replays moq_wire and slab, and tests the
# lifetimes of handles and of what borrows from them, in `kept`, under AddressSanitizer and ThreadSanitizer. The full run checks that every C and C++ function is called.
#
# With arguments, it runs only the named tests and skips the C and C++ coverage checks.
set -euo pipefail

crates=(boundary moq_wire slab)
known=("${crates[@]}" async handles messages go swift)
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
! wants async handles go || needed+=(lent=lent_c)
! wants moq_wire messages go swift || needed+=(moq_wire=moq_wire_c)
! wants slab handles go swift || needed+=(slab=slab_c)
! wants go swift || needed+=(kept=kept_c)
libraries "${needed[@]}"

# Handles, borrows and threads, as no recorded call has them. It ignores what refused calls return.
handles() {
	program "$1" "snek-ffi/replay/$1" -Wno-unused-result
	run "$1"
}
# Tasks that race with their cancellation, and the end of the runtime. `async.sh` also runs these with ThreadSanitizer.
async() {
	program "$1" "snek-ffi/replay/$1"
	run "$1"
}
messages() {
	program "$1" "snek-ffi/replay/$1"
	run "$1"
}
# A header of another ABI than the library's fails to link, though the program calls nothing.
skew() {
	local language=$1 header=slab.h own=$out/skew.$1 hash other=0123456789abcdef it
	[ "$language" = c ] || header=slab.hpp
	mkdir -p "$own/same"
	cp -r "$out/headers/slab_c/include/." "$own/same"
	cp -r "$own/same" "$own/other"
	hash=$(sed -nE 's/^void slab_abi_([0-9a-f]{16})\(void\);$/\1/p' "$own/same/slab.h")
	[ "${#hash}" = 16 ] || { echo "slab.h names no witness" >&2 && return 1; }
	sed -i.old "s/$hash/$other/g" "$own/other/"slab.h*
	printf '#include "%s"\nint main(void) { return 0; }\n' "$header" >"$own/main.$language"
	for it in same other; do
		"compile_$language" -fsanitize=address -I "$own/$it" -c "$own/main.$language" -o "$own/$it.o"
	done
	link() { "compile_$language" -fsanitize=address "$own/$1.o" "$out/lib/libslab_c.$extension" "-Wl,-rpath,$out/lib" -o "$own/$1.run"; }
	link same && "$own/same.run"
	if link other >"$own/log" 2>&1; then
		echo "$language linked a library of another ABI" >&2
		return 1
	fi
	grep -q "slab_abi_$other" "$own/log" || { cat "$own/log" >&2 && return 1; }
	echo "$language refuses to link another ABI"
}
go() {
	mkdir "$out/go"
	cp -r snek-ffi/go/. "$out/go"
	# Its library is one file, which cgo compiles with the package.
	snek-ffi/example.sh bind "$out/bind"
	"$out/bind" snek-ffi/cut go "$out/go/by_hand"
	"$out/bind" rattle/lent go "$out/go/by_hand"
	"$out/bind" rattle/kept go "$out/go/by_hand"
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
for it in "${crates[@]}" async handles messages; do ! wants "$it" || all+=("$it.c" "$it.cpp"); done
# Bash 3.2 treats an empty array as unset under `set -u`.
for it in ${all[@]+"${all[@]}"}; do
	case $it in
	go) go & ;;
	async.* | handles.* | messages.*) "${it%.*}" "$it" & ;;
	# Replay Signal, its payloads and Refused out parameters with short enums in C11, C23 and C++23.
	boundary.*)
		if [ "$it" = boundary.c ]; then
			replay boundary23.c rattle/boundary rattle/boundary/mir -std=c23 -fshort-enums &
			jobs+=($!)
		fi
		replay "$it" rattle/boundary rattle/boundary/mir -fshort-enums &
		;;
	*) replay "$it" "rattle/${it%.*}" "rattle/${it%.*}/mir" & ;;
	esac
	jobs+=($!)
done
if wants slab; then
	for it in c cpp; do
		skew "$it" &
		jobs+=($!)
	done
fi
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1
[ $# = 0 ] || exit 0

names=$(IFS='|' && echo "${crates[*]}|lent")
all_called "^($names)_"
all_called_cpp "^($names|snek::ref(_mut)?<)" boundary.hpp lent.hpp moq_wire.hpp slab.hpp
