#!/usr/bin/env bash
# Exercise both roles of a library whose production MIR ships with a program.
set -euo pipefail
unset SNEK_SEED_CACHE

cd "$(dirname "$0")/.."
snek=$(realpath "${SNEK_BIN:?set SNEK_BIN to the snek executable}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/cache/snek" "$work/rattle/low"/{src,proofs/ForTests} "$work/rattle/top"/{src,proofs}
for shared in runners rattle; do
	ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/$shared" "$work/cache/snek/$shared"
done
export XDG_CACHE_HOME=$work/cache CARGO_MANIFEST_DIR=$work
cp snek.toml .gitattributes "$work/"
# Its `skipped` names this one, which has to be there.
mkdir "$work/rattle/corpus"
cd "$work"
git init -q .
touch rattle/low/snek.toml
printf '%s\n' 'deps = ["low"]' '[rs]' 'exports = ["top::main"]' 'no-interp-reason = "No interpreter case takes a main without input."' >rattle/top/snek.toml
echo 'fn main() -> u8 { low::zero() }' >rattle/top/src/main.rt
printf '%s\n' 'pub fn zero() -> u8 { 0 }' '#[test]' 'fn check_zero() { assert!(zero() == 0); }' >rattle/low/src/lib.rt
proofs=rattle/low/proofs
echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"$proofs/Lib.antt"
cp "$proofs/Lib.antt" rattle/top/proofs/
cat >"$proofs/ForTests.antt" <<'ANTT'
pub mod Helper
from RattleGenerated.Prelude use true, false, refl, ◌≡◌
test_only : true ≡ true
test_only = refl
ANTT
echo '-- Nested test module' >"$proofs/ForTests/Helper.antt"
git add .

production() {
	"$snek" prove --write top
	"$snek" explain --json top | jq -er '.[].steps[] | [.name, .key] | @tsv' >steps
}
tests() {
	"$snek" prove --tests --json low >tested
	jq -e '.ran | index("low-tests.theorem") != null' tested >/dev/null
}
production
mir=rattle/top/mir
cp "$mir"/{sources,rpkg}.sha256 .
cp .tmp/proofs/top.mir .
package=$work/cache/snek/mir/$(head -c 64 rpkg.sha256).rpkg.zst
cp "$package" rpkg.zst
mv steps before
tests
for file in "$proofs/ForTests.antt" "$proofs/ForTests/Helper.antt"; do
	echo '-- edited test proof' >>"$file"
	production
	cmp before steps
	cmp top.mir .tmp/proofs/top.mir
	cmp sources.sha256 "$mir/sources.sha256"
	cmp rpkg.sha256 "$mir/rpkg.sha256"
	cmp rpkg.zst "$package"
	tests
done
sed -i 's/true ≡ true/true ≡ false/' "$proofs/ForTests.antt"
if "$snek" prove --tests low >log 2>&1; then
	echo 'A false ForTests proof passed' >&2
	exit 1
fi
grep -F 'ForTests.antt' log
