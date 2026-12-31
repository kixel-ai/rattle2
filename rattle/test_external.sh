#!/usr/bin/env bash
# Proves a crate that uses crates of two other repositories with the pinned Rattle, in a checkout and a cache of its own, and
# checks what `snek` refuses of them. The repositories are on this host. It needs the toolchain.
set -euo pipefail
unset SNEK_SEED_CACHE

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'chmod -R u+w "$work" && rm -rf "$work"' EXIT
cargo build -q -p snek
snek=$(realpath "${CARGO_TARGET_DIR:-target}")/debug/snek

fail() {
	echo "FAIL: $*" >&2
	cat "$work/log" >&2 || true
	echo "FAIL: $*" >&2
	exit 1
}
says() { grep -qF -- "$1" "$work/log" || fail "it doesn't say: $1"; }

mkdir -p "$work/cache/snek" "$work/ours/rattle/corpus" "$work/store"
ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/rattle" "$work/cache/snek/rattle"
# Keep the toolchain's runner but none of the receipts of other runs. Elsewhere the Rust decides, and there is none.
if [ "$(uname -m)" = x86_64 ]; then
	cp -r "${XDG_CACHE_HOME:-$HOME/.cache}/snek/runners" "$work/cache/snek/"
fi
cp snek.toml "$work/ours"
cp snek/src/mir/curl.sh "$work/store/curl"
chmod +x "$work/store/curl"
export SNEK_R2_ENDPOINT=https://r2.test SNEK_R2_BUCKET=bucket SNEK_R2_ACCESS_KEY_ID=testid SNEK_R2_SECRET_ACCESS_KEY=testsecret
export XDG_CACHE_HOME=$work/cache CARGO_MANIFEST_DIR=$work/ours PATH=$work/store:$PATH
# Git gets these in place of what a manifest names.
export GIT_CONFIG_COUNT=2
export GIT_CONFIG_KEY_0=url.$work/codecs.insteadOf GIT_CONFIG_VALUE_0=https://example.com/codecs
export GIT_CONFIG_KEY_1=url.$work/base.insteadOf GIT_CONFIG_VALUE_1=https://example.com/base

crate() {
	mkdir -p "$1"/{src,proofs}
	echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"$1/proofs/Lib.antt"
	echo "$2" >"$1/snek.toml"
	cat >"$1/src/$3"
}
commit() {
	git -C "$1" add -A
	git -C "$1" -c user.name=a -c user.email=a@example.com -c commit.gpgSign=false -c core.hooksPath=/dev/null commit -q --allow-empty -m more
	git -C "$1" rev-parse HEAD
}
pin() { printf '[external.%s]\ngit = "https://example.com/%s"\nrev = "%s"\npath = "rattle/%s"\n' "$1" "$2" "$3" "$1"; }

git init -q "$work/base" && git init -q "$work/codecs" && git init -q "$work/ours"
printf 'rattle/** -text\n' >"$work/ours/.gitattributes"
crate "$work/base/rattle/test_low" '' lib.rt <<'RATTLE'
#[total]
pub fn low(x: u32) -> u64
    ensures { result ≡ x }
{
    x as u64
}
RATTLE
touch "$work/base/snek.toml"
base=$(commit "$work/base")

codecs=$work/codecs
pin test_low base "$base" >"$codecs/snek.toml"
crate "$codecs/rattle/test_beside" 'deps = ["test_low"]' lib.rt <<'RATTLE'
#[total]
pub fn beside(x: u32) -> u64
    ensures { result ≡ x }
{
    test_low::low(x)
}
RATTLE
# It also uses a crate that its repository lacks, as `snek` brings it.
crate "$codecs/rattle/test_double" 'deps = ["record", "test_beside"]' lib.rt <<'RATTLE'
#[total]
pub fn double(x: u32) -> u64
    ensures { result ≡ 2 * x }
{
    test_beside::beside(x) * 2
}
RATTLE
good=$(commit "$codecs")
echo more >"$codecs/README.md"
same=$(commit "$codecs")
sed -i 's/(x) \* 2/(x) * 3/' "$codecs/rattle/test_double/src/lib.rt"
false=$(commit "$codecs")

cd "$work/ours"
cp snek.toml "$work/root.toml"
use() { { cat "$work/root.toml" && pin test_double codecs "$1"; } >snek.toml; }
use "$good"
crate rattle/test_shipped 'deps = ["test_double"]
[rs]
exports = ["test_shipped::six"]
no-interp-reason = "This checks where crates come from."' main.rt <<'RATTLE'
use test_double::double;

pub fn six() -> u64
    ensures { result ≡ 6 }
{
    double(3)
}

fn main() -> u8
    ensures { result ≡ 0 }
{
    (six() - 6) as u8
}
RATTLE
git add .
beside=rattle/test_shipped/mir
run() { "$snek" "$@" >"$work/log" 2>&1; }

run prove --write || fail "a program that uses crates of two other repositories"
says 'rattle/test_shipped: proven'
for crate in test_double test_beside test_low; do says "external/$crate: proven"; done
for name in "$good:rattle/test_double/src/lib.rt" "$good:rattle/test_beside/proofs/Lib.antt" "$good:snek.toml" "$base:rattle/test_low/snek.toml" rattle/record/src/lib.rt; do
	grep -qF "  $name" "$beside/sources.sha256" || fail "sources.sha256 lacks $name"
done
run prove --check || fail "--check of what --write wrote"
says '0 steps ran'
run upload || fail "an upload"
cp -r "$beside" "$work/beside"

# A host that only has the MIR needs no Git, and gets none of the repositories.
mkdir "$work/elsewhere"
elsewhere() { XDG_CACHE_HOME=$work/elsewhere GIT_CONFIG_COUNT=0 run "$@"; }
elsewhere fetch || fail "a fetch"
says 'fetched the MIR of test_shipped, which proves nothing here'
elsewhere rs emit test_shipped --out "$work/emitted" || fail "a translation"
[ ! -e "$work/elsewhere/snek/git" ] || fail "a host that proves nothing got a repository"

# A file of the cached commit that someone edited.
edited=$work/cache/snek/git/$good/rattle/test_double/src/lib.rt
[ ! -w "$edited" ] || [ "$(id -u)" = 0 ] || fail "the cached commit can be written to"
chmod u+w "$edited"
cp "$edited" "$work/lib.rt"
echo '// An edit.' >>"$edited"
if run prove --check; then fail "an edited file of a cached commit was proven"; fi
says "rattle/test_double/src/lib.rt isn't what that commit has"
cp "$work/lib.rt" "$edited"
run prove --check || fail "the commit as it was"

# A line that sources.sha256 lacks.
sed -i "\|$good:rattle/test_beside/src/lib.rt|d" "$beside/sources.sha256"
if run prove --check; then fail "--check passed without a source of another repository"; fi
says 'DIFFERS rattle/test_shipped/mir/sources.sha256'
if elsewhere fetch; then fail "a fetch passed without a source of another repository"; fi
says "aren't those that one proof wrote"
rm -r "$beside" && cp -r "$work/beside" "$beside"

# Another commit, which has the same crates, and then one whose contract is false.
use "$same"
if elsewhere fetch; then fail "a fetch took the MIR of another commit"; fi
says 'is of other sources than these'
if run prove --check; then fail "--check passed the MIR of another commit"; fi
says 'DIFFERS rattle/test_shipped/mir/sources.sha256'
says '0 steps ran'
use "$false"
if run prove --check; then fail "a false contract of another repository was proven"; fi
says 'external/test_double: FAILED at test_double.theorem'
says 'rattle/test_shipped: FAILED at test_double.theorem'

for floating in main HEAD "${good:0:12}"; do
	use "$floating"
	if run prove --check; then fail "the floating $floating was taken"; fi
	# shellcheck disable=SC2016 # It quotes a key.
	says '[external.test_double] has a `rev` that isn'"'"'t the 40 digits of a commit'
done

echo "snek passes with crates of other repositories"
