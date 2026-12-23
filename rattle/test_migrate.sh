#!/usr/bin/env bash
# Tests migrate.sh on a small crate of Rust and one that uses it, which come out proven. It needs the toolchain.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fail() { echo "FAIL: $*" >&2 && cat "$work/log" >&2 && exit 1; }
migrate() { rattle/migrate.sh "$work/rust/$1" "$work/new/$1" "${@:2}" >"$work/log" 2>&1; }

mkdir -p "$work"/rust/{test_ones,test_uses}/src
cat >"$work/rust/test_ones/src/lib.rs" <<'RUST'
pub fn ones() -> impl Iterator<Item = u8> {
    vec![1u8].into_iter()
}
#[cfg(not(test))]
pub fn has_ones() -> bool {
    let mut it = ones();
    it.next().is_some()
}
#[cfg(test)]
#[path = "fixtures/tests.rs"]
mod tests;
RUST
mkdir "$work/rust/test_ones/src/fixtures"
echo '#[kio::test] async fn a() {}' >"$work/rust/test_ones/src/fixtures/tests.rs"
cat >"$work/rust/test_uses/src/lib.rs" <<'RUST'
pub fn borrowed(_f: &(impl Fn(u8) -> u8 + ?Sized)) {}
/// Has a comment, which Rattle's place of the function comes after.
pub fn starts<I: IntoIterator<Item = u8>>(all: I) -> bool {
    for it in all {
        return it == 1;
    }
    test_ones::has_ones()
}
RUST
migrate test_ones || fail "a crate whose tests and iterators need changes"
if migrate test_uses; then fail "a crate was proven without its dependency"; fi
grep -q "^error: .*test_ones" "$work/log" || fail "it failed elsewhere"
rm -r "$work/new/test_uses"
cp -r "$work/new/test_ones" "$work/dep"
migrate test_uses --dep "$work/new/test_ones" || fail "a crate with a dependency"
grep -q "I::IntoIter: Drop" "$work/new/test_uses/src/lib.rt" || fail "no bound for the iterator"
diff -r "$work/dep" "$work/new/test_ones" >&2 || fail "the dependency changed"

# A dependency that isn't proven can't be used.
printf 'pub fn wrong() -> u8\n    ensures { result ≡ 2 }\n{\n    1\n}\n' >>"$work/new/test_ones/src/lib.rt"
rm -r "$work/new/test_uses"
if migrate test_uses --dep "$work/new/test_ones"; then fail "a false contract in a dependency was proven"; fi
grep -q "test_ones.theorem failed" "$work/log" || fail "it failed elsewhere"

echo "migrate.sh passes"
