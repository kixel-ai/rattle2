#!/usr/bin/env bash
# Sourced by the tests that call a library from C and C++. `$out` is their folder, `$library` what they call, and `$flags` where its
# headers are. All of it runs with AddressSanitizer. `$writer` is snek-ffi/examples/replay.
# shellcheck disable=SC2154 # Those are set by then.
set -euo pipefail

mkdir "$out/c" "$out/cpp"
runtime=$(rustc --print target-libdir)
# Nix's compilers would optimize, for checks that AddressSanitizer makes too. That takes C++ minutes, and inlines what nm should find.
export NIX_HARDENING_ENABLE=
flags+=(-D_GNU_SOURCE -Wall -Wextra -Werror "-fsanitize=address,undefined")
# Rust's own runtime, for C and Rust alike. A trap needs none.
if [ "$(uname)" = Darwin ]; then
	flags+=(-fsanitize-trap=undefined)
	link=("$runtime/librustc-stable_rt.asan.dylib" "-Wl,-rpath,$runtime")
else
	flags+=(-fsanitize-undefined-trap-on-error)
	link=(-rdynamic "-Wl,--whole-archive" "$runtime/librustc-stable_rt.asan.a" "-Wl,--no-whole-archive" -lm -lpthread -ldl)
fi
export ASAN_OPTIONS=detect_leaks=1

# Compiles and links the program that a file has, by the file's name.
program() {
	local compile
	case $1 in *.c) compile=(cc -std=c11) ;; *) compile=(c++ -std=c++23) ;; esac
	"${compile[@]}" "${flags[@]}" "${@:3}" -c "$2" -o "$out/${1##*.}/${1%.*}.o"
	"${compile[0]}" "$out/${1##*.}/${1%.*}.o" "$library" "-Wl,-rpath,$(dirname "$library")" "${link[@]}" -o "$out/$1.run"
}
# Each takes a second or two. A mistake may have one wait for itself.
run() {
	local status=0
	timeout -k 5 120 "$out/$1.run" "${@:2}" || status=$?
	[ "$status" != 124 ] || echo "$1 ${*:2} hangs" >&2
	return "$status"
}
# Writes the C or C++ that makes a folder's recorded calls, and runs it: `replay CRATE.LANGUAGE FOLDER ARGUMENTS...`.
replay() {
	"$writer" "${1##*.}" "$2" >"$out/$1"
	# A value that hides its fields may have nothing that tells one from another, and what is written here is no example.
	local quiet=(-Wno-unused-variable)
	[ "${1##*.}" = c ] || quiet+=(-Wno-missing-field-initializers -Wno-pessimizing-move -Wno-redundant-move -Wno-tautological-compare)
	program "$1" "$out/$1" "${quiet[@]}"
	run "$1" "$3"
}

# That each function of the library whose name matches was called.
all_called() {
	# Apple's lists only names, and each with one more `_`.
	nm -u "$out"/c/*.o | sed -nE 's/^ *(U )?_?([a-z][A-Za-z0-9_]*)$/\2/p' | sort -u >"$out/called"
	nm -g "$library" | sed -n 's/^[0-9a-f]* T _\{0,1\}//p' | grep -E "$1" | sort -u >"$out/exported"
	if [ ! -s "$out/exported" ] || ! comm -13 "$out/called" "$out/exported" >"$out/uncalled" || [ -s "$out/uncalled" ]; then
		echo "no test calls:" >&2
		cat "$out/uncalled" >&2
		exit 1
	fi
	echo "C agrees, in $(wc -l <"$out/exported") functions"
}
# The same of these C++ headers. Only GCC compiles inline functions that nothing calls.
all_called_cpp() {
	local it names=$1
	c++ -Werror -fkeep-inline-functions -E -x c++ /dev/null >/dev/null 2>&1 || return 0
	functions() {
		nm -C --defined-only "$@" | sed -nE 's/^[0-9a-f]* [TW] //p' | grep -v ' std::' | grep -E "$names" | sort -u
	}
	for it in "${@:2}"; do
		echo "#include \"$it\"" >"$out/$it.all.cpp"
		c++ -std=c++23 "${flags[@]}" -fno-sanitize=all -fkeep-inline-functions -c "$out/$it.all.cpp" -o "$out/$it.all.o"
	done
	functions "$out"/*.all.o >"$out/written"
	functions "$out"/cpp/*.o >"$out/called"
	if [ ! -s "$out/written" ] || ! comm -13 "$out/called" "$out/written" >"$out/uncalled" || [ -s "$out/uncalled" ]; then
		echo "no test calls, of C++:" >&2
		cat "$out/uncalled" >&2
		exit 1
	fi
	echo "C++ agrees, in $(wc -l <"$out/written") functions"
}
# Writes the Go packages and the recorded calls of these folders to the Go module in "$out/go", and runs all of its tests, with
# `$sanitize`. They have to call each function.
#
# Go's own AddressSanitizer uses the C compiler's runtime, which the library shares then. cgocheck2 looks for pointers to Go's
# memory where C could keep them. Nothing may wait for longer than a minute.
go_agrees() {
	local it
	for it in "$@"; do "$writer" go "$it" "$out/go"; done
	(
		cd "$out/go"
		beside=$(dirname "$library")
		export RATTLE=$OLDPWD/rattle GOEXPERIMENT=cgocheck2 GOTOOLCHAIN=local GOPROXY=off
		export CGO_LDFLAGS="$library -Wl,-rpath,$beside"
		nix develop "$OLDPWD#go" --command go test "${sanitize[@]}" -count=1 -timeout 60s -coverpkg=./go/... -coverprofile=covered .
		nix develop "$OLDPWD#go" --command go tool cover -func=covered >functions
		# Every function that a caller sees, but for those that only make text. The runtime is the same in each package, so there
		# one that calls it is enough.
		if awk '$2 ~ /^[A-Z]/ && $2 !~ /^(Error|String)$/ { sub(/.*\/snek\.go/, "snek.go"); if ($3 == "0.0%") all[$1 " " $2]; else called[$1 " " $2] }
			END { for (it in all) if (!(it in called)) print it }' functions | grep .; then
			echo "no test calls these functions of Go" >&2
			exit 1
		fi
		echo "Go agrees, in $(awk '$2 ~ /^[A-Z]/' functions | wc -l) functions"
	)
}
