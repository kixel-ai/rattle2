#!/usr/bin/env bash
# test.sh [PART...]
#
# Tests prove.sh on small crates: what holds is proven, what doesn't leaves no verdict, an edit proves again only what it
# can affect, and a trial leaves nothing behind. It needs the toolchain. The parts run side by side.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
root=$(mktemp -d "$PWD/.tmp/test.XXXXXX")
trap 'rm -rf "$root"' EXIT

fail() { echo "FAIL: $*" >&2 && cat "$work/log" >&2 && exit 1; }
prove() { rattle/prove.sh --proofs-in "$proofs" "$@" >"$work/log" 2>&1; }
try() { rattle/prove.sh --trial "$@" >"$work/log" 2>&1; }
# Whether the last run did this step, or found what it makes in the cache.
did() { grep -q " s  $1\$" "$work/log"; }
cached() { grep -q "^ cached    $1\$" "$work/log"; }

# exits STATUS PROGRAM: runs a program that has no other output.
exits() {
	local status=0
	rattle/sandbox.sh --offline --proofs-in "$proofs" "/proofs/$2" 2>/dev/null || status=$?
	[ "$status" = "$1" ] || fail "$2 exits with $status"
}

# double NAME FACTOR: a function whose contract holds if the factor is 2.
double() {
	printf '#[total]\npub fn %s(x: u32) -> u64\n    ensures { result ≡ 2 * x }\n{\n    %s * (x as u64)\n}\n\n' "$1" "$2"
}

# program CRATE: a program that uses this crate's `double`.
program() {
	printf 'use %s::double;\n\nfn main() -> u8\n    ensures { result ≡ 6 }\n{\n    double(3) as u8\n}\n' "$1"
}

# crate NAME ROOT: a crate whose root is stdin.
crate() {
	mkdir -p "$work/$1"/{src,proofs}
	echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"$work/$1/proofs/Lib.antt"
	cat >"$work/$1/src/$2.rt"
}

edits() {
	double double 2 | crate test_double lib
	program test_double | crate test_program main
	local crates=("$work/test_double" "$work/test_program") library=$work/test_double/src/lib.rt
	prove --executable "${crates[@]}" || fail "a true contract across two crates"
	[ -s "$proofs/test_program.mir" ] || fail "no MIR"
	exits 6 test_program

	prove --executable "${crates[@]}" || fail "the same again"
	if grep -q " s  " "$work/log"; then fail "what hasn't changed was proven again"; fi
	[ -s "$proofs/test_program.mir" ] || fail "no MIR from the cache"

	cp "$proofs/test_program.mir" "$work/before.mir"
	echo "// A comment." >>"$library"
	prove "${crates[@]}" || fail "the same with a comment"
	did test_double.theorem || fail "an edited crate wasn't proven again"
	if ! cached test_program || ! cached test_program.mir; then fail "a comment proved a crate above it again"; fi
	cmp "$work/before.mir" "$proofs/test_program.mir" || fail "a comment changed the MIR"

	# A cache that a step finds could make it accept anything.
	touch "$proofs/test_double.theorem.cache/planted"
	sed -i 's/2 \* (x as u64)/x as u64 * 2/' "$library"
	prove "${crates[@]}" || fail "another body for the same contract"
	[ ! -e "$proofs/test_double.theorem.cache/planted" ] || fail "a step started with an old cache"
	did test_program.mir || fail "a verdict was kept, though a body below it changed"
	cached test_program || fail "a body proved the theorem above it again"

	sed -i 's/result ≡ 2 \* x/result ≡ x * 2/' "$library"
	prove "${crates[@]}" || fail "another contract that says the same"
	did test_program.theorem || fail "a theorem was kept, though a contract below it changed"

	prove --unproved "${crates[@]}" || fail "a build without proofs"
	exits 6 test_program-unproved
}

tests() {
	{ double double 2 && printf '#[test]\nfn doubles() {\n    assert!(double(3) == 6);\n}\n'; } | crate test_double lib
	prove --tests "$work/test_double" || fail "a passing test"
	grep -q "1 passed, 0 failed" "$work/log" || fail "the test didn't run"
	sed -i 's/double(3) == 6/double(3) == 7/' "$work/test_double/src/lib.rt"
	if prove --tests "$work/test_double"; then fail "a failing test passed"; fi
	grep -q "0 passed, 1 failed" "$work/log" || fail "the tests failed elsewhere"

	# A test sees a body below that no contract speaks of.
	printf 'pub fn number() -> u8 {\n    1\n}\n' | crate test_below lib
	printf '#[test]\nfn is_one() {\n    assert!(test_below::number() == 1);\n}\n' | crate test_above lib
	prove --tests "$work"/{test_below,test_above} || fail "a passing test of a crate below"
	sed -i 's/^    1$/    2/' "$work/test_below/src/lib.rt"
	if prove --tests "$work"/{test_below,test_above}; then fail "a test ran with an old body of a crate below"; fi
	cached test_above-tests || fail "a body proved the tests above it again"
	grep -q "0 passed, 1 failed" "$work/log" || fail "the tests above failed elsewhere"
}

falsehoods() {
	double double 2 | crate test_double lib
	program test_double | crate test_program main
	local crates=("$work/test_double" "$work/test_program")
	prove "${crates[@]}" || fail "a true contract"
	sed -i 's/result ≡ 6/result ≡ 7/' "$work/test_program/src/main.rt"
	if prove "${crates[@]}"; then fail "a false contract was proven"; fi
	[ ! -e "$proofs/test_program.mir" ] || fail "a false contract left an older verdict"

	sed -i 's/result ≡ 7/result ≡ 6/' "$work/test_program/src/main.rt"
	prove "${crates[@]}" || fail "the true contract again"
	[ -s "$proofs/test_program.mir" ] || fail "no MIR again"
	double double 3 >"$work/test_double/src/lib.rt"
	if prove "${crates[@]}"; then fail "a false contract of a library was proven"; fi
	grep -q "test_double.theorem failed" "$work/log" || fail "it failed elsewhere"
	[ ! -e "$proofs/test_program.mir" ] || fail "a false contract of a library left its program's older verdict"
}

# A library with so much to prove that the program above it is done first.
slow() {
	{ double double 2 && for i in {1..150}; do double "double$i" 2; done && double wrong 3; } | crate test_slow lib
	program test_slow | crate test_last main
	local crates=("$work/test_slow" "$work/test_last")
	if prove "${crates[@]}"; then fail "a false contract of a slow library was proven"; fi
	did test_last.theorem || fail "the program has to be done before the library, or this tests nothing"
	grep -q "test_slow.theorem failed" "$work/log" || fail "the slow library failed elsewhere"
	[ -z "$(find "$proofs" -name '*.key' -o -name '*.mir')" ] || fail "a crate above a false contract got a key or a verdict"

	sed -i 's/ 3 \*/ 2 */' "$work/test_slow/src/lib.rt"
	: >"$work/log"
	prove "${crates[@]}" &
	until did test_last.theorem; do
		kill -0 $! 2>/dev/null || fail "the slow library was done too early, or this tests nothing"
		sleep 0.05
	done
	echo "// A comment." >>"$work/test_slow/src/lib.rt"
	if wait $!; then fail "a crate that changed while it was proven got a verdict"; fi
	[ -z "$(find "$proofs" -name '*.key' -o -name '*.mir')" ] || fail "a crate that changed while it was proven got a key or a verdict"
}

# A job with a folder of its own starts from what this checkout has proven, and changes nothing there.
job() {
	double double 2 | crate test_job_double lib
	program test_job_double | crate test_job main
	local crates=("$work/test_job_double" "$work/test_job")
	rattle/prove.sh "${crates[@]}" >"$work/log" 2>&1 || fail "a true contract in this checkout's folder"
	sed -i 's/result ≡ 6/result ≡ 7/' "$work/test_job/src/main.rt"
	if prove "${crates[@]}"; then fail "a job of its own proved a false contract"; fi
	cached test_job_double || fail "a job of its own didn't start from this checkout's proofs"
	[ ! -e "$proofs/test_job.mir" ] || fail "a job of its own took this checkout's verdict"
	[ -s .tmp/proofs/test_job.mir ] || fail "a job of its own changed this checkout's proofs"
	double double 3 >"$work/test_job_double/src/lib.rt"
	sed -i 's/result ≡ 7/result ≡ 6/' "$work/test_job/src/main.rt"
	rm -r "$proofs"
	if prove "${crates[@]}"; then fail "a job of its own took a proof of another body"; fi
	cached test_job || fail "the program had to come from this checkout's proofs, or this tests nothing"
	[ ! -e "$proofs/test_job.mir" ] || fail "a job of its own took this checkout's verdict"
}

trial() {
	double double 2 | crate test_trial_double lib
	{ program test_trial_double && printf '\nfn other() -> u8\n    ensures { result ≡ 1 }\n{\n    2\n}\n'; } | crate test_trial main
	local crates=("$work/test_trial_double" "$work/test_trial") trials=.tmp/trials
	if try "${crates[@]}"; then fail "a trial missed a false contract"; fi
	try "${crates[@]}" --only main || fail "a trial of a function that holds"
	grep -q "^trial: " "$work/log" || fail "a trial doesn't say that it is one"
	if grep -qiw proven "$work/log"; then fail "a trial says that something is proven"; fi
	if try "${crates[@]}" --only other; then fail "a trial missed a false contract of the function that it was given"; fi
	if try "${crates[@]}" --only nothing; then fail "a trial of no function passed"; fi
	[ -z "$(find $trials -name '*.key' -o -name '*.mir' -o -name '*.typing' -o -name '*.theorem')" ] || fail "a trial left what a proof makes"

	touch $trials/test_trial.trial.cache/planted
	try "${crates[@]}" --only main || fail "the same trial again"
	[ -e $trials/test_trial.trial.cache/planted ] || fail "a trial didn't keep its cache"
	if prove "${crates[@]}"; then fail "a proof took what a trial left"; fi
	echo >>$trials/logic
	try "${crates[@]}" --only main || fail "a trial after another logic"
	[ ! -e $trials/test_trial.trial.cache/planted ] || fail "a trial kept a cache of another logic"
}

if [ $# = 0 ]; then set -- edits tests falsehoods slow job trial; fi
parts=()
for part; do
	(
		trap - EXIT
		work=$root/$part proofs=$root/$part/proofs
		mkdir "$work"
		"$part"
	) &
	parts+=($!)
done
failed=
for part in "${parts[@]}"; do wait "$part" || failed=yes; done
[ ! "$failed" ] || exit 1
echo "prove.sh passes"
