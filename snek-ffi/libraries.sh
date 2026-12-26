#!/usr/bin/env bash
# libraries.sh [moq | sessions | python]...
#
# Calls two libraries of several proven crates from C and C++. In each, a value of one crate goes into a function of another. Of
# `ffi`'s, it also makes each call that Rattle's interpreter recorded of a function that the library has, and calls all of them, from
# Go too. All of it runs with AddressSanitizer.
#
# With arguments, it runs only those: `ffi`'s, the other one, or that Python is refused.
set -euo pipefail

known=(moq sessions python)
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
out=$(mktemp -d "$PWD/.tmp/libraries.XXXXXX")
trap 'rm -rf "$out"' EXIT
# shellcheck source=snek-ffi/programs.sh
. snek-ffi/programs.sh

sessions="snek-ffi/replay/sessions"
needed=()
! wants moq || needed+=(ffi=rattle2_moq_c)
! wants sessions || needed+=("$sessions=sessions_c")
libraries "${needed[@]}"

# A program written by hand, `by_hand NAME FILE`.
by_hand() {
	program "$1" "$2"
	run "$1"
}
go() {
	mkdir "$out/go"
	cp snek-ffi/go/{go.mod,replay_test.go} ffi/library_test.go "$out/go/"
	go_agrees ffi
}
# A library of several crates gets one Python package with a module for each
# crate.  Keep this smoke test here because it exercises the same package
# layout as the C/C++/Go library checks.
python() {
	"$snek" ffi ffi --lang python --out "$out/python"
	local package="$out/python/python/rattle2_moq"
	for module in moq_wire slab moq_auth moq_mux_core; do
		test -f "$package/$module/__init__.py"
		test -f "$package/$module/__init__.pyi"
	done
}

all=()
! wants moq || all+=("by_hand test.c ffi/test.c" "by_hand test.cpp ffi/test.cpp" "replay calls.c ffi rattle" "replay calls.cpp ffi rattle" go)
! wants sessions || all+=("by_hand sessions.c $sessions/test.c" "by_hand sessions.cpp $sessions/test.cpp")
! wants python || all+=(python)
failed=0 jobs=()
for it in "${all[@]}"; do
	$it &
	jobs+=($!)
done
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1
wants moq || exit 0

all_called "^rattle2_moq_"
all_called_cpp "^(rattle2_moq|snek::ref(_mut)?<)" rattle2_moq.hpp
