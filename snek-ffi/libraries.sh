#!/usr/bin/env bash
# libraries.sh
#
# Calls two libraries of several proven crates from C and C++. In each, a value of one crate goes into a function of another. Of
# `ffi`'s, it also makes each call that Rattle's interpreter recorded of a function that the library has, and calls all of them, from
# Go too. All of it runs with AddressSanitizer.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/libraries.XXXXXX")
trap 'rm -rf "$out"' EXIT
# shellcheck source=snek-ffi/programs.sh
. snek-ffi/programs.sh

sessions="snek-ffi/replay/sessions"
libraries ffi=rattle2_moq_c "$sessions=sessions_c"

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
# It is refused before anything is written.
python() {
	local said
	if said=$("$snek" ffi ffi --lang c,python --out "$out/python" 2>&1) || [ -e "$out/python" ] ||
		! grep -q "no Python yet for a library" <<<"$said"; then
		echo "Python isn't refused: $said" >&2
		return 1
	fi
}

failed=0 jobs=()
for it in "by_hand test.c ffi/test.c" "by_hand test.cpp ffi/test.cpp" "replay calls.c ffi rattle" "replay calls.cpp ffi rattle" go \
	"by_hand sessions.c $sessions/test.c" "by_hand sessions.cpp $sessions/test.cpp" python; do
	$it &
	jobs+=($!)
done
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1

all_called "^rattle2_moq_"
all_called_cpp "^(rattle2_moq|snek::ref(_mut)?<)" rattle2_moq.hpp
