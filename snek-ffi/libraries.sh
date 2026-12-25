#!/usr/bin/env bash
# libraries.sh
#
# Calls two libraries of several proven crates from C and C++. In each, a value of one crate goes into a function of another. Of
# `ffi`'s, it also makes each call that Rattle's interpreter recorded of a function that the library has, and calls all of them.
# That one runs with AddressSanitizer. The other has the same glue, and would take three times as long to build with it.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
# Always the same folder, which one run uses at a time and starts empty. To Cargo, the same crate elsewhere is another one.
exec 8>.tmp/libraries.lock
flock 8
folder=$PWD/.tmp/libraries
trap 'rm -rf "$folder"' EXIT
rm -rf "$folder"
mkdir "$folder"
# It takes half as long without what only a debugger reads.
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0

# setup FOLDER CARGO...: has CARGO build the library of a folder, and gets the rest ready to call it.
setup() {
	out=$folder/$(basename "$1")
	mkdir "$out"
	rattle/snek.sh ffi "$1" --lang c,cpp --out "$out/package" >"$out/written"
	"${@:2}" build --message-format=json-render-diagnostics --manifest-path "$out/package/Cargo.toml" \
		--target-dir "$PWD/.tmp/target-libraries/$(basename "$1")" >"$out/built"
	library=$(jq -ers '[.[] | select(.reason == "compiler-artifact") | .filenames[] | select(test("\\.(so|dylib)$"))] | last' "$out/built")
	cp "$library" "$out/"
	library=$out/$(basename "$library")
	flags=(-I "$out/package/include" -I snek-ffi/replay)
	# shellcheck source=snek-ffi/programs.sh
	. snek-ffi/programs.sh
}
# Runs each of these commands at once.
each() {
	local job failed=0 jobs=()
	for job in "$@"; do
		$job &
		jobs+=($!)
	done
	for job in "${jobs[@]}"; do wait "$job" || failed=1; done
	return "$failed"
}
# A program written by hand, `by_hand NAME FOLDER`.
by_hand() {
	program "$1" "$2/$1"
	run "$1"
}

# The replay, and what C and C++ have in test.c and test.cpp.
go() {
	local sanitize=(-asan)
	if [ "$(uname)" = Darwin ]; then
		echo "Go has no AddressSanitizer on a Mac"
		return
	fi
	mkdir "$out/go"
	cp snek-ffi/go/{go.mod,replay_test.go} ffi/library_test.go "$out/go/"
	go_agrees ffi
}

moq() {
	setup ffi rattle/snek.sh test --target asan --
	writer=$out/writer
	snek-ffi/example.sh replay "$writer"
	each "by_hand test.c ffi" "by_hand test.cpp ffi" "replay calls.c ffi rattle" "replay calls.cpp ffi rattle" go
	all_called "^rattle2_moq_"
	all_called_cpp "^(rattle2_moq|snek::ref(_mut)?<)" rattle2_moq.hpp
}
sessions() {
	setup snek-ffi/replay/sessions cargo
	each "by_hand test.c snek-ffi/replay/sessions" "by_hand test.cpp snek-ffi/replay/sessions"
	echo "a stream goes from one session into another"
}
# It is refused before anything is written.
python() {
	local said
	if said=$(rattle/snek.sh ffi ffi --lang c,python --out "$folder/python" 2>&1) || [ -e "$folder/python" ] ||
		! grep -q "no Python yet for a library" <<<"$said"; then
		echo "Python isn't refused: $said" >&2
		return 1
	fi
}
each moq sessions python
