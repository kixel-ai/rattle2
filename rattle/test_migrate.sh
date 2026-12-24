#!/usr/bin/env bash
# Tests migrate.sh on small crates of Rust, which come out proven, in rattle/ too, and rattle/thiserror. It needs the toolchain.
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

# As Rust, an order without laws and a sum that may overflow are fine, and nobody has to call the crate unconfined.
mkdir -p "$work"/rust/{test_rust,test_calls}/src
echo 'pub mod last;' >"$work/rust/test_rust/src/lib.rs"
cat >"$work/rust/test_rust/src/last.rs" <<'RUST'
#[derive(PartialEq, Eq)]
pub struct Last(u8);
impl Ord for Last {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.0.cmp(&self.0)
    }
}
impl PartialOrd for Last {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
#[cfg(not(test))]
pub fn sum(a: Last, b: Last) -> u8 {
    a.max(b).0 + 1
}
RUST
if migrate test_rust; then fail "native Rattle took an order without laws"; fi
rm -r "$work/new/test_rust"
migrate test_rust --rust || fail "a crate as Rust"
grep -q "may still panic" "$work/log" || fail "it doesn't say what isn't proven"
echo 'pub fn one(a: test_rust::last::Last, b: test_rust::last::Last) -> u8 { test_rust::last::sum(a, b) }' >"$work/rust/test_calls/src/lib.rs"
migrate test_calls --dep "$work/new/test_rust" || fail "a native crate that uses one that is Rust"
echo 'pub fn wrong(a: u8) -> u8 { unsafe { *(a as *const u8) } }' >>"$work/rust/test_rust/src/last.rs"
rm -r "$work/new/test_rust"
if migrate test_rust --rust; then fail "a read of any address was proven"; fi
grep -q "last-wrong" "$work/log" || fail "it failed elsewhere"

# `thiserror` takes the attributes as they are, in both, and shows what the crate of that name does.
rattle/snek.sh prove --tests thiserror >"$work/log" 2>&1 || fail "the derive of errors"
mkdir -p "$work/rust/test_errors/src"
cat >"$work/rust/test_errors/src/lib.rs" <<'RUST'
#[derive(thiserror::Error, Debug, Clone)]
pub enum Error {
    #[error("no more than {max}")]
    Full { max: usize },
    #[error("not text")]
    Text(#[from] std::str::Utf8Error),
}
pub fn read(bytes: &[u8]) -> Result<&str, Error> {
    Ok(std::str::from_utf8(bytes)?)
}
RUST
migrate test_errors --dep rattle/thiserror || fail "a crate with errors"
rm -r "$work/new/test_errors"
migrate test_errors --rust --dep rattle/thiserror || fail "a crate with errors, as Rust"
echo '#[derive(thiserror::Error, Debug)] pub enum Named { #[error("named")] It { #[from] why: Error } }' >>"$work/rust/test_errors/src/lib.rs"
rm -r "$work/new/test_errors"
if migrate test_errors --rust --dep rattle/thiserror; then fail "an attribute that the derive doesn't take was left out"; fi
grep -q "no rule of the macro matches" "$work/log" || fail "it failed elsewhere"

# In rattle/, of a copy of this checkout, where `snek` finds them by the `snek.toml` that it writes.
copy=$work/copy
mkdir "$copy"
git ls-files -z -co --exclude-standard | xargs -0 cp -P --parents -t "$copy"
git -C "$copy" init -q
git -C "$copy" add .
target=$(realpath "${CARGO_TARGET_DIR:-target}")
within() { CARGO_TARGET_DIR=$target "$copy/rattle/migrate.sh" "$work/rust/$1" "$copy/rattle/$1" "${@:2}" >"$work/log" 2>&1; }
within test_ones || fail "a crate in rattle/"
if within test_uses --dep "$work/dep"; then fail "a crate in rattle/ has a dependency that isn't there"; fi
grep -q "isn't in rattle/" "$work/log" || fail "it failed elsewhere"
within test_uses --dep "$copy/rattle/test_ones" || fail "a crate in rattle/ with a dependency"
CARGO_TARGET_DIR=$target "$copy/rattle/snek.sh" prove test_uses >"$work/log" 2>&1 || fail "its snek.toml lacks something"
grep -q "^rattle/test_uses: proven" "$work/log" || fail "it isn't proven"

echo "migrate.sh passes"
