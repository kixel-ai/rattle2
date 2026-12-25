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
includes=()
for it in "${crates[@]}" lent; do includes+=(-I "$out/asan/headers/$it/include"); done

flags=("${includes[@]}" -I snek-ffi/replay)
# shellcheck source=snek-ffi/programs.sh
. snek-ffi/programs.sh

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

go() {
	local library=$library sanitize=(-asan)
	if [ "$(uname)" = Darwin ]; then
		echo "Go has no AddressSanitizer on a Mac, so its tests see no leak and no use after free here"
		build debug
		library=$built sanitize=()
	fi
	mkdir "$out/go"
	cp -r snek-ffi/go/. "$out/go"
	MIR2RS_PLANTED=${GO_MISTAKE:-} go_agrees "${crates[@]/#/rattle/}"
}

jobs=()
all=(go)
for it in "${crates[@]}" handles messages; do all+=("$it.c" "$it.cpp"); done
for it in ${PROGRAMS:-"${all[@]}"}; do
	case $it in go) go & ;; handles.* | messages.*) "${it%.*}" "$it" & ;; *) replay "$it" "rattle/${it%.*}" "rattle/${it%.*}/mir" & ;; esac
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1
[ -z "${PROGRAMS:-}" ] || exit 0

names=$(IFS='|' && echo "${crates[*]}|lent")
all_called "^($names)_"
headers=()
for it in "${crates[@]}" lent; do headers+=("$it.hpp"); done
all_called_cpp "^($names|snek::ref(_mut)?<)" "${headers[@]}"
