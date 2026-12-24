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

# A mistake, the test of `cargo test -p snek-ffi` that sees it or `c` and a program of test.sh, and what that then says.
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
	if [[ "$test" = "c "* ]]; then
		MIR2RS_PLANTED=$mistake PROGRAMS=${test#c } snek-ffi/test.sh --no-default-features --features "$features" >"$out/$mistake" 2>&1 || status=$?
	else
		(cd snek-ffi && MIR2RS_PLANTED=$mistake cargo test -q -p snek-ffi --features planted "$test" -- --exact) >"$out/$mistake" 2>&1 || status=$?
	fi
	seen "$status" "$message" "$out/$mistake" && echo "seen: $mistake" && return
	echo "no test sees $mistake, or for another reason than '$message':" >&2
	tail -40 "$out/$mistake" >&2
	return 1
}

# The same tests see nothing wrong without a mistake.
cargo test -q -p snek-ffi --features planted >"$out/right" 2>&1 || { cat "$out/right" >&2 && exit 1; }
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
