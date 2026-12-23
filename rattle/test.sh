#!/usr/bin/env bash
# Tests prove.sh on small crates: what holds is proven, and what doesn't leaves no verdict. It needs the toolchain.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
proofs=.tmp/proofs

fail() { echo "FAIL: $*" >&2 && cat "$work/log" >&2 && exit 1; }
prove() { rattle/prove.sh "$@" >"$work/log" 2>&1; }

mkdir -p "$work"/{test_double,test_program}/{src,proofs}
for crate in test_double test_program; do
	echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"$work/$crate/proofs/Lib.antt"
done
cat >"$work/test_double/src/lib.rt" <<'RATTLE'
#[total]
pub fn double(x: u32) -> u64
    ensures { result ≡ 2 * x }
{
    x as u64 * 2
}
RATTLE
cat >"$work/test_program/src/main.rt" <<'RATTLE'
use test_double::double;

fn main() -> u8
    ensures { result ≡ 6 }
{
    double(3) as u8
}
RATTLE
crates=("$work/test_double" "$work/test_program")

prove --executable "${crates[@]}" || fail "a true contract across two crates"
[ -s "$proofs/test_program.mir" ] || fail "no MIR"
status=0
rattle/sandbox.sh --offline --proofs /proofs/test_program 2>/dev/null || status=$?
[ "$status" = 6 ] || fail "the program exits with $status"

prove --executable "${crates[@]}" || fail "the same again"
[ "$(grep -c cached "$work/log")" = 2 ] || fail "what hasn't changed was proven again"

# A cache that a step finds could make it accept anything.
touch "$proofs/test_double.theorem.cache/planted"
sed -i 's/x as u64 \* 2/2 * (x as u64)/' "$work/test_double/src/lib.rt"
prove "${crates[@]}" || fail "another body for the same contract"
[ ! -e "$proofs/test_double.theorem.cache/planted" ] || fail "a step started with an old cache"
grep -q test_program.mir "$work/log" || fail "a verdict was kept, though a body below it changed"

prove --unproved "${crates[@]}" || fail "a build without proofs"
status=0
rattle/sandbox.sh --offline --proofs /proofs/test_program-unproved 2>/dev/null || status=$?
[ "$status" = 6 ] || fail "the unproved program exits with $status"

printf '#[test]\nfn doubles() {\n    assert!(double(3) == 6);\n}\n' >>"$work/test_double/src/lib.rt"
prove --tests "$work/test_double" || fail "a passing test"
grep -q "1 passed, 0 failed" "$work/log" || fail "the test didn't run"
sed -i 's/double(3) == 6/double(3) == 7/' "$work/test_double/src/lib.rt"
if prove --tests "$work/test_double"; then fail "a failing test passed"; fi
grep -q "0 passed, 1 failed" "$work/log" || fail "the tests failed elsewhere"

sed -i 's/result ≡ 6/result ≡ 7/' "$work/test_program/src/main.rt"
if prove "${crates[@]}"; then fail "a false contract was proven"; fi
[ ! -e "$proofs/test_program.mir" ] || fail "a false contract left an older verdict"

sed -i 's/result ≡ 7/result ≡ 6/' "$work/test_program/src/main.rt"
prove "${crates[@]}" || fail "the true contract again"
[ -s "$proofs/test_program.mir" ] || fail "no MIR again"
sed -i 's/2 \* (x as u64)/3 * (x as u64)/' "$work/test_double/src/lib.rt"
if prove "${crates[@]}"; then fail "a false contract of a library was proven"; fi
grep -q "test_double.theorem failed" "$work/log" || fail "it failed elsewhere"
[ ! -e "$proofs/test_program.mir" ] || fail "a false contract of a library left its program's older verdict"

echo "prove.sh passes"
