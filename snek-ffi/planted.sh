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

# A mistake, the test of `cargo test -p snek-ffi` that sees it or `c` and a program of test.sh, and what that then says. `go` is
# the Go of test.sh, over a library without the mistake. None of these hangs, and Go's own limit would stop one after a minute.
mistakes='
leaf-loop | leaf::test::a_loop | left == right
leaf-recursion | leaf::test::a_call_of_itself | left == right
leaf-futex | leaf::test::a_futex | left == right
leaf-pointer | leaf::test::a_function_pointer | left == right
leaf-dyn | leaf::test::a_method | left == right
leaf-stand-in | leaf::test::a_stand_in | left == right
leaf-drop | collect::test::what_the_glue_drops | !facts
leaf-partial | leaves | it takes a lock, so nothing proves
loan-first | collect::test::a_result_of_either | left == right
object-sync | c handles | error[E0277]
enum-discriminant | c handles | error[E0080]
argument-swap | c boundary | of boundary.s calls.txt, plain: this isn.t so
free-items | c boundary | LeakSanitizer
free-inside | c moq_wire | LeakSanitizer
variant-number | c boundary | of boundary.s calls.txt, plain: this isn.t so
early-end | c handles | lends: this isn.t so
end-first | c handles | heap-use-after-free
go-swap | go | of calls.txt: got
go-exclusive | go | got <nil>, not slab: the object is borrowed
go-moved | go | a handle.s value was moved out
go-leak | go | LeakSanitizer
go-early | go | heap-use-after-free
go-dangling | go | invalid pointer found on stack
go-twice | go | heap-use-after-free
go-early-end | go | heap-use-after-free
go-forget | go | LeakSanitizer
'

# Whether a run failed, and said this.
seen() {
	local status=$1 message=$2 output=$3
	[ "$status" != 0 ] && grep -q -- "$(sed 's/\[/\\[/g; s/\]/\\]/g' <<<"$message")" "$output"
}
one() {
	local mistake=$1 test=$2 message=$3 status=0
	local features=planted
	[ "$test" != "c moq_wire" ] || features+=,moq_wire
	if [ "$test $(uname)" = "go Darwin" ]; then
		echo "not on a Mac: $mistake"
		return
	elif [ "$test" = go ]; then
		GO_MISTAKE=$mistake PROGRAMS=go snek-ffi/test.sh --features planted >"$out/$mistake" 2>&1 || status=$?
	elif [[ "$test" = "c "* ]]; then
		MIR2RS_PLANTED=$mistake PROGRAMS=${test#c } snek-ffi/test.sh --no-default-features --features "$features" >"$out/$mistake" 2>&1 || status=$?
	else
		(cd snek-ffi && MIR2RS_PLANTED=$mistake cargo test -q -p snek-ffi --features planted "$test" -- --exact) >"$out/$mistake" 2>&1 || status=$?
	fi
	seen "$status" "$message" "$out/$mistake" && echo "seen: $mistake" && return
	echo "no test sees $mistake, or for another reason than '$message':" >&2
	tail -40 "$out/$mistake" >&2
	return 1
}

# The same tests see nothing wrong without a mistake. A doctest would have none, and another Cargo can replace what it links.
cargo test -q -p snek-ffi --lib --tests --features planted >"$out/right" 2>&1 || { cat "$out/right" >&2 && exit 1; }
failed=0
while IFS='|' read -r mistake test message; do
	read -r mistake <<<"$mistake"
	read -r test <<<"$test"
	read -r message <<<"$message"
	if [ -n "$mistake" ] && { [ $# = 0 ] || [[ " $* " = *" $mistake "* ]]; }; then
		one "$mistake" "$test" "$message" </dev/null || failed=1
	fi
done <<<"$mistakes"
# None is left out.
if [ $# = 0 ]; then
	grep -rhoE 'plant!\(' snek-ffi/src | wc -l >"$out/planted"
	[ "$(grep -c '|' <<<"$mistakes")" = "$(cat "$out/planted")" ] || { echo "planted.sh doesn't have each mistake of snek-ffi/src" >&2 && failed=1; }
fi
exit "$failed"
