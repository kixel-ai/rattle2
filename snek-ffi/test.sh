#!/usr/bin/env bash
# test.sh [FEATURES]
#
# Calls every C function that `snek ffi` writes for `boundary`, `moq_wire` and `slab` from C. It makes each call that Rattle's
# interpreter recorded, in each form that the function has, and compares the answers. All of it, the Rust too, runs with
# AddressSanitizer, which has to find a planted leak and two planted double frees. `lent` is a library written by hand.
#
# `go` makes the same calls of `moq_wire` and `slab` with the package that `snek ffi --lang go` writes.
#
# PROGRAMS has the programs to run, for planted.sh, and GO_MISTAKE one that only the Go has. With none, it runs all of them, and checks that they call every function.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/snek-ffi.XXXXXX")
trap 'rm -rf "$out"' EXIT

# Cargo puts a program and a library at one path, whatever their features, and planted.sh builds others at the same time.
exec 9>.tmp/snek-ffi.lock
flock 9
rattle/snek.sh test --target asan -- build --lib --message-format=json-render-diagnostics -p ffi-replay "$@" >"$out/built.json"
library=$(jq -ers '[.[] | select(.reason == "compiler-artifact" and .target.name == "ffi_replay") | .filenames[] | select(test("\\.(so|dylib)$"))] | last' "$out/built.json")
cp "$library" "$out/"
library=$out/$(basename "$library")
# What writes the replays has the same mistakes as the library, and none of its other features.
planted=()
[[ " $* " != *planted* ]] || planted=(--features planted)
cargo build -q -p snek-ffi --example replay "${planted[@]}" --message-format=json-render-diagnostics >"$out/writer.json"
writer=$(jq -ers '[.[] | select(.reason == "compiler-artifact" and .executable) | .executable] | last' "$out/writer.json")
cp "$writer" "$out/writer"
writer=$out/writer
flock -u 9
# The library's build script put the headers there.
headers=$(jq -ers '[.[] | select(.reason == "build-script-executed" and (.package_id | contains("ffi-replay"))) | .out_dir] | last' "$out/built.json")
crates=(boundary moq_wire slab)
includes=()
for it in "${crates[@]}" lent; do includes+=(-I "$headers/$it/include"); done

runtime=$(rustc --print target-libdir)
flags=(-std=c11 -D_GNU_SOURCE -Wall -Wextra -Werror "-fsanitize=address,undefined" "${includes[@]}" -I snek-ffi/replay)
# Rust's own runtime, for C and Rust alike. A trap needs none.
if [ "$(uname)" = Darwin ]; then
	flags+=(-fsanitize-trap=undefined)
	link=("$runtime/librustc-stable_rt.asan.dylib" "-Wl,-rpath,$runtime")
	# There it doesn't look into the thread-locals of a thread that still runs, as those that keep values which aren't `Send` do.
	echo 'leak:dyld::ThreadLocalVariables' >"$out/reachable"
	export LSAN_OPTIONS=suppressions=$out/reachable:print_suppressions=0
else
	flags+=(-fsanitize-undefined-trap-on-error)
	link=(-rdynamic "-Wl,--whole-archive" "$runtime/librustc-stable_rt.asan.a" "-Wl,--no-whole-archive" -lm -lpthread -ldl)
fi
export ASAN_OPTIONS=detect_leaks=1

program() {
	cc "${flags[@]}" -c "${@:3}" "$2" -o "$out/$1.o"
	cc "$out/$1.o" "$library" "-Wl,-rpath,$(dirname "$library")" "${link[@]}" -o "$out/$1"
}

replay() {
	"$writer" "rattle/$1" >"$out/$1.c"
	program "$1" "$out/$1.c"
	local mode
	sed -n 's/^static void replay_\(.*\)(const char \*folder) {$/\1/p' "$out/$1.c" >"$out/$1.modes"
	while read -r mode; do
		"$out/$1" "$mode" "rattle/$1/mir"
	done <"$out/$1.modes"
}
# Handles, borrows and threads, as no recorded call has them. It ignores what refused calls return.
handles() {
	program handles snek-ffi/replay/handles.c -Wno-unused-result
	"$out/handles"
	local mistake
	for mistake in leak double double-handle; do
		if "$out/handles" "$mistake" 2>"$out/$mistake"; then
			echo "AddressSanitizer doesn't see the planted $mistake" >&2
			exit 1
		fi
		grep -qE 'LeakSanitizer|heap-use-after-free|double-free' "$out/$mistake" || { cat "$out/$mistake" >&2 && exit 1; }
	done
}
messages() {
	program messages snek-ffi/replay/messages.c
	"$out/messages"
}
# Go's own AddressSanitizer uses the C compiler's runtime, which the library shares then. cgocheck2 looks for pointers to Go's
# memory where C could keep them. Nothing may wait for longer than a minute.
go() {
	local it folder
	if [ "$(uname)" = Darwin ]; then
		echo "Go has no AddressSanitizer on a Mac, so nothing tests its package here"
		return
	fi
	folder=$(dirname "$library")
	mkdir "$out/go"
	cp -r snek-ffi/go/. "$out/go"
	for it in moq_wire slab; do MIR2RS_PLANTED=${GO_MISTAKE:-} "$writer" --go "$out/go" "rattle/$it"; done
	(
		cd "$out/go"
		export RATTLE=$OLDPWD/rattle GOEXPERIMENT=cgocheck2 GOTOOLCHAIN=local GOPROXY=off
		export CGO_LDFLAGS="$library -Wl,-rpath,$folder"
		nix develop "$OLDPWD#go" --command go test -asan -count=1 -timeout 60s -coverpkg=./go/... -coverprofile=covered .
		nix develop "$OLDPWD#go" --command go tool cover -func=covered >functions
		# Every function that a caller sees, but for those that only make text.
		if awk '$3 == "0.0%" && $2 ~ /^[A-Z]/ && $2 !~ /^(Error|String)$/' functions | grep .; then
			echo "no test calls these functions of Go" >&2
			exit 1
		fi
	)
}

jobs=()
for it in ${PROGRAMS:-"${crates[@]}" handles messages go}; do
	case $it in handles | messages | go) "$it" & ;; *) replay "$it" & ;; esac
	jobs+=($!)
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
[ "$failed" = 0 ] || exit 1
[ -z "${PROGRAMS:-}" ] || exit 0

# Every function of the library that no program has called.
# Apple's lists only names, and each with one more `_`.
nm -u "$out"/*.o | sed -nE 's/^ *(U )?_?([a-z][A-Za-z0-9_]*)$/\2/p' | sort -u >"$out/called"
nm -g "$library" | sed -n 's/^[0-9a-f]* T _\{0,1\}//p' | grep -E "^($(IFS='|' && echo "${crates[*]}")|lent)_" | sort -u >"$out/exported"
if ! comm -13 "$out/called" "$out/exported" >"$out/uncalled" || [ -s "$out/uncalled" ]; then
	echo "no test calls:" >&2
	cat "$out/uncalled" >&2
	exit 1
fi
echo "all agree, in $(wc -l <"$out/exported") functions of C"
