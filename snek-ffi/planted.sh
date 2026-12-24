#!/usr/bin/env bash
# planted.sh [MISTAKE...]
#
# Has `snek-ffi` make each mistake below, one at a time, and checks that a test sees it for the right reason. Nothing is proven
# of `snek-ffi`, so only this says that its tests would find a mistake in it. The feature `planted` has them, and
# MIR2RS_PLANTED picks one at run time.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
out=$(mktemp -d "$PWD/.tmp/snek-ffi-planted.XXXXXX")
trap 'rm -rf "$out"' EXIT

# A mistake, the test of `cargo test -p snek-ffi` that sees it or a program of test.sh, and what that then says.
# `go` is the Go of test.sh, over a library without the mistake. None of them hangs: Go stops its tests after a minute, test.sh
# stops a program after two minutes, and this each run after ten, and either isn't seen.
mistakes='
leaf-loop | leaf::test::a_loop | left == right
leaf-recursion | leaf::test::a_call_of_itself | left == right
leaf-futex | leaf::test::a_futex | left == right
leaf-pointer | leaf::test::a_function_pointer | left == right
leaf-dyn | leaf::test::a_method | left == right
leaf-stand-in | leaf::test::a_stand_in | left == right
leaf-drop | collect::test::what_the_glue_drops | !facts
leaf-partial | leaves | it takes a lock, so nothing proves
loan-first | collect::test::borrows_that_no_crate_needs | Function {
object-sync | handles.c | error[E0277]
enum-discriminant | handles.c | values: this isn.t so
silent-copy | handles.c | stays: this isn.t so
used-after-move | handles.c | moves: this isn.t so
freed-twice | handles.c | heap-use-after-free
never-freed | handles.c | holds: this isn.t so
lent-forever | handles.c | heap-use-after-free
early-end | handles.c | lends: this isn.t so
held-forever | handles.c | borrows: this isn.t so
wrong-variant | boundary.c | of boundary.s calls.txt: this isn.t so
swapped-variants | boundary.c | is no variant
cpp-argument-swap | slab.cpp | of slab.s calls.txt: this isn.t so
cpp-empty-none | handles.cpp | borrows: this isn.t so
cpp-status | handles.cpp | moves: this isn.t so
cpp-silent-copy | handles.cpp | stays: this isn.t so
cpp-freed-twice | handles.cpp | heap-use-after-free
cpp-given-kept | handles.cpp | heap-use-after-free
go-argument-swap | go | s calls.txt: this isn.t so
go-silent-copy | go | 1 of these were large, not 0
go-moved | go | got <nil>, not boundary: the value was freed
go-copied | go | got <nil>, not boundary: the value was freed
go-equal | go | == doesn.t compile where
go-freed-twice | go | heap-use-after-free
go-early-end | go | heap-use-after-free
go-forget | go | LeakSanitizer
go-early | go | a call failed: slab: the value was freed
go-lender-forgotten | go | a handle was freed while a use held it
go-read-loose | go | got <nil>, not boundary: the value is still borrowed
go-kept | go::test::a_borrow_of_what_go_has | noescape
'

# Whether a run failed, and said this.
seen() {
	local status=$1 message=$2 output=$3
	[ "$status" != 0 ] && [ "$status" != 124 ] && ! grep -q ' hangs$' "$output" && grep -q -- "$(sed 's/\[/\\[/g; s/\]/\\]/g' <<<"$message")" "$output"
}
one() {
	local mistake=$1 test=$2 message=$3 status=0
	local features=planted
	[[ "$test" != messages.* ]] || features+=,moq_wire
	[[ "$test" != slab.* ]] || features+=,slab
	if [ "$test $(uname)" = "go Darwin" ] && [[ "$message" = LeakSanitizer || "$message" = heap-use-after-free ]]; then
		echo "not on a Mac, where Go has no AddressSanitizer: $mistake"
		return
	elif [ "$test" = go ]; then
		GO_MISTAKE=$mistake PROGRAMS=go timeout -k 5 600 snek-ffi/test.sh --features planted >"$out/$mistake" 2>&1 || status=$?
	elif [[ "$test" = *.c || "$test" = *.cpp ]]; then
		MIR2RS_PLANTED=$mistake PROGRAMS=$test timeout -k 5 600 snek-ffi/test.sh --no-default-features --features "$features" >"$out/$mistake" 2>&1 || status=$?
	else
		(cd snek-ffi && MIR2RS_PLANTED=$mistake timeout -k 5 600 cargo test -q -p snek-ffi --features planted --target-dir ../.tmp/target-planted "$test" -- --exact) >"$out/$mistake" 2>&1 || status=$?
	fi
	seen "$status" "$message" "$out/$mistake" && echo "seen: $mistake" && return
	echo "no test sees $mistake, or for another reason than '$message':" >&2
	tail -40 "$out/$mistake" >&2
	return 1
}

# The same tests see nothing wrong without a mistake.
cargo test -q -p snek-ffi --features planted --target-dir .tmp/target-planted >"$out/right" 2>&1 || { cat "$out/right" >&2 && exit 1; }
failed=0
while IFS='|' read -r mistake test message; do
	read -r mistake <<<"$mistake"
	read -r test <<<"$test"
	read -r message <<<"$message"
	if [ -n "$mistake" ] && { [ $# = 0 ] || [[ " $* " = *" $mistake "* ]]; }; then
		one "$mistake" "$test" "$message" </dev/null || failed=1
	fi
done <<<"$mistakes"
# None is left out, here or by the planted.sh of a language.
if [ $# = 0 ]; then
	cat snek-ffi/src/*.rs snek-ffi/src/*/*.rs | python3 -c 'import re, sys; print(*re.findall(r"plant!\(.*?\"([a-z-]+)\" =>", sys.stdin.read(), re.S), sep="\n")' >"$out/names"
	while read -r mistake; do
		grep -qE "^$mistake \|" snek-ffi/planted.sh snek-ffi/*/planted.sh || { echo "no planted.sh has $mistake" >&2 && failed=1; }
	done <"$out/names"
fi
exit "$failed"
