#!/usr/bin/env bash
# test.sh [FEATURES]
#
# Calls every C function that `snek ffi` writes for `boundary`, `moq_wire` and `slab` from C, and every C++ one from C++. It makes
# each call that Rattle's interpreter recorded, in each form that the function has, and compares the answers. All of it, the Rust
# too, runs with AddressSanitizer, but for Go on a Mac. That has to find a planted leak and two planted double frees in C and in
# C++. `lent` is a library written by hand. `go` makes the same calls of `moq_wire` and `slab` with the package that
# `snek ffi --lang go` writes.
#
# PROGRAMS has the programs to run, such as `boundary.c` or `handles.cpp`, for planted.sh. With none, it runs all of them, and
# checks that they call every function. GO_MISTAKE is one that only the Go has.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/snek-ffi.XXXXXX")
trap 'rm -rf "$out"' EXIT

# Builds the library for one of the targets of `just test`, and copies it to a folder of that name, with the headers that its
# build script wrote. `built` is where. Cargo has one path for each, whatever their features, so only one run does this at a time.
# Those with planted mistakes have a target directory of their own, as other commands build the right ones without this lock.
features=("$@") planted=()
[[ " $* " != *planted* ]] || features+=(--target-dir "$PWD/.tmp/target-planted/asan") planted=(--features planted)
exec 9>.tmp/snek-ffi.lock
build() {
	flock 9
	rattle/snek.sh test --target "$1" -- build --lib --message-format=json-render-diagnostics -p ffi-replay "${features[@]}" >"$out/$1.json"
	built=$(jq -ers '[.[] | select(.reason == "compiler-artifact" and .target.name == "ffi_replay") | .filenames[] | select(test("\\.(so|dylib)$"))] | last' "$out/$1.json")
	mkdir "$out/$1"
	cp "$built" "$out/$1/"
	cp -r "$(jq -ers '[.[] | select(.reason == "build-script-executed" and (.package_id | contains("ffi-replay"))) | .out_dir] | last' "$out/$1.json")" "$out/$1/headers"
	flock -u 9
	built=$out/$1/$(basename "$built")
}
build asan
library=$built
# What writes the replays has the same mistakes as the library, and none of its other features.
writer=$out/writer
snek-ffi/example.sh replay "$writer" "${planted[@]}"
crates=(boundary moq_wire slab)
mkdir "$out/c" "$out/cpp"
includes=()
for it in "${crates[@]}" lent; do includes+=(-I "$out/asan/headers/$it/include"); done

runtime=$(rustc --print target-libdir)
# Nix's compilers would optimize, for checks that AddressSanitizer makes too. That takes C++ minutes, and inlines what nm should find.
export NIX_HARDENING_ENABLE=
flags=(-D_GNU_SOURCE -Wall -Wextra -Werror "-fsanitize=address,undefined" "${includes[@]}" -I snek-ffi/replay)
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

replay() {
	local crate=${1%.*}
	"$writer" "${1##*.}" "rattle/$crate" >"$out/$1"
	# A value that hides its fields may have nothing that tells one from another, and what is written here is no example.
	local quiet=(-Wno-unused-variable)
	[ "${1##*.}" = c ] || quiet+=(-Wno-missing-field-initializers -Wno-pessimizing-move -Wno-redundant-move -Wno-tautological-compare)
	program "$1" "$out/$1" "${quiet[@]}"
	run "$1" "rattle/$crate/mir"
}
# Handles, borrows and threads, as no recorded call has them. It ignores what refused calls return.
handles() {
	program "$1" "snek-ffi/replay/$1" -Wno-unused-result
	run "$1"
	local mistake
	for mistake in leak double double-moved; do
		if run "$1" "$mistake" 2>"$out/$1.$mistake"; then
			echo "AddressSanitizer doesn't see the planted $mistake of $1" >&2
			exit 1
		fi
		grep -qE 'LeakSanitizer|heap-use-after-free|double-free' "$out/$1.$mistake" || { cat "$out/$1.$mistake" >&2 && exit 1; }
	done
}
messages() {
	program "$1" "snek-ffi/replay/$1"
	run "$1"
}

# Go's own AddressSanitizer uses the C compiler's runtime, which the library shares then. cgocheck2 looks for pointers to Go's
# memory where C could keep them. Nothing may wait for longer than a minute.
go() {
	local it folder library=$library sanitize=(-asan)
	if [ "$(uname)" = Darwin ]; then
		echo "Go has no AddressSanitizer on a Mac, so its tests see no leak and no use after free here"
		build debug
		library=$built sanitize=()
	fi
	folder=$(dirname "$library")
	mkdir "$out/go"
	cp -r snek-ffi/go/. "$out/go"
	for it in "${crates[@]}"; do MIR2RS_PLANTED=${GO_MISTAKE:-} "$writer" go "rattle/$it" "$out/go"; done
	(
		cd "$out/go"
		export RATTLE=$OLDPWD/rattle GOEXPERIMENT=cgocheck2 GOTOOLCHAIN=local GOPROXY=off
		export CGO_LDFLAGS="$library -Wl,-rpath,$folder"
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

jobs=()
all=(go)
for it in "${crates[@]}" handles messages; do all+=("$it.c" "$it.cpp"); done
for it in ${PROGRAMS:-"${all[@]}"}; do
	case $it in go) go & ;; handles.* | messages.*) "${it%.*}" "$it" & ;; *) replay "$it" & ;; esac
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1
[ -z "${PROGRAMS:-}" ] || exit 0

# Every function of the library that no program has called.
# Apple's lists only names, and each with one more `_`.
nm -u "$out"/c/*.o | sed -nE 's/^ *(U )?_?([a-z][A-Za-z0-9_]*)$/\2/p' | sort -u >"$out/called"
nm -g "$library" | sed -n 's/^[0-9a-f]* T _\{0,1\}//p' | grep -E "^($(IFS='|' && echo "${crates[*]}")|lent)_" | sort -u >"$out/exported"
if ! comm -13 "$out/called" "$out/exported" >"$out/uncalled" || [ -s "$out/uncalled" ]; then
	echo "no test calls:" >&2
	cat "$out/uncalled" >&2
	exit 1
fi

# The same of the C++ headers. Only GCC compiles inline functions that nothing calls.
if c++ -Werror -fkeep-inline-functions -E -x c++ /dev/null >/dev/null 2>&1; then
	functions() {
		nm -C --defined-only "$@" | sed -nE 's/^[0-9a-f]* [TW] //p' | grep -v ' std::' | grep -E "^($(IFS='|' && echo "${crates[*]}")|lent|snek::ref(_mut)?<)" | sort -u
	}
	for it in "${crates[@]}" lent; do
		echo "#include \"$it.hpp\"" >"$out/$it.all.cpp"
		c++ -std=c++23 "${includes[@]}" -fkeep-inline-functions -c "$out/$it.all.cpp" -o "$out/$it.all.o"
	done
	functions "$out"/*.all.o >"$out/written"
	functions "$out"/cpp/*.o >"$out/called"
	if [ ! -s "$out/written" ] || ! comm -13 "$out/called" "$out/written" >"$out/uncalled" || [ -s "$out/uncalled" ]; then
		echo "no test calls, of C++:" >&2
		cat "$out/uncalled" >&2
		exit 1
	fi
	echo "C++ agrees, in $(wc -l <"$out/written") functions"
fi
echo "C agrees, in $(wc -l <"$out/exported") functions"
