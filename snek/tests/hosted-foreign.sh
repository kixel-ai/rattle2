#!/usr/bin/env bash
# Exercise the installed command on a checkout with its own manifests and cache.
set -euo pipefail
unset SNEK_NO_CACHE SNEK_SEED_CACHE CARGO_MANIFEST_DIR
cd "$(dirname "$0")/../.."
snek=$(realpath "${SNEK_BIN:?set SNEK_BIN to the snek under test}")
original=$PWD/snek/tests/hosted-foreign
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work"/{cache/snek,rattle/corpus}
for dir in rattle git runners; do
	ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/$dir" "$work/cache/snek/$dir"
done
export XDG_CACHE_HOME="$work/cache"
cp snek.toml "$work/"
cd "$work"
crate=rattle/fixture
cp -r "$original" "$crate"
cp "$crate/native.c" "$crate/link.c"
# An embedded source path must stay stable across fresh staging directories.
echo 'const char fixture_source[] = __FILE__;' >>"$crate/link.c"
manifest=$crate/snek.toml
list=$crate/imports.axioms
git init -q .
git add snek.toml rattle

fail() {
	cat result.json >&2
	echo "hosted foreign fixture failed: $*" >&2
	exit 1
}
build() {
	local expected=$1
	shift
	"$snek" prove --json "$@" fixture >result.json || fail "$*"
	jq -e '.ok and any(.crates[]; .status == "unproved" and .target == null)
		and any(.notes[]; .text | contains("tested (mir2llvm)"))
		and any(.notes[]; (.text | contains("verified rattle/fixture/imports.axioms")) and
			(.text | contains("conditional on fixture::foreign::add, fixture::foreign::double")))' result.json >/dev/null || fail "missing link report"
	cmp "$list" .tmp/proofs/fixture-unproved.axioms
	.tmp/proofs/fixture-unproved >actual
	printf '%s\n' "$expected" | diff -u - actual
}
conditional() {
	jq -e 'any(.crates[]; .target == "mir" and .status == "conditional" and
		(.axioms | sort) == ["fixture::foreign::add", "fixture::foreign::double"])
		and all(.crates[]; .status != "proven")' result.json >/dev/null || fail "conditional MIR proof"
}
rebuilt() {
	jq -e '.ran | index("fixture.build") != null' result.json >/dev/null || fail "reused a stale executable"
}
reused() {
	jq -e '.ran | index("fixture.build") == null' result.json >/dev/null || fail "missed the executable cache"
}
refuse() {
	if "$snek" prove --json --hosted --unproved fixture >result.json; then fail "accepted $1"; fi
	grep -Eq -- "$1" result.json || fail "expected $1"
	echo "refused as expected: $1"
}

# The table alone must leave the native bootstrap and verdict path intact.
if [ "$(uname -m)" = x86_64 ]; then
	"$snek" prove --json fixture >result.json || fail "native proof"
	conditional
	.tmp/proofs/fixture >native
	printf '42\n' | diff -u - native
fi
build 42 --hosted --executable
conditional
rebuilt
build 42 --hosted --unproved
jq -e 'all(.crates[]; .status == "unproved")' result.json >/dev/null || fail "unproved build claimed a proof"
reused
if [ "$(uname -m)" = x86_64 ]; then
	# The native proof runs first. A wrong native axiom must stop the hosted
	# build and leave neither of the old hosted outputs in place.
	sed -i 's/fixture_double/wrong_symbol/' "$crate/native.axioms"
	if "$snek" prove --json --hosted --executable fixture >result.json; then fail "accepted wrong native axioms"; fi
	jq -e '(.ok | not) and any(.failures[]; .step == "fixture.axioms" and
		any(.problems[]; .message | contains("the verdict rests on other axioms")))' result.json >/dev/null || fail "native axiom check"
	if [ -e .tmp/proofs/fixture-unproved ] || [ -e .tmp/proofs/fixture-unproved.axioms ]; then
		fail "stale hosted outputs after proof failure"
	fi
	echo "refused as expected: native verdict needs other axioms"
	cp "$original/native.axioms" "$crate/native.axioms"
	build 42 --hosted --unproved
	reused
	# A native replacement has no verified list. It must retire its predecessor's.
	"$snek" prove --json --foreign fixture >result.json || fail "native imports"
	cc -o image "$crate/native.c" .tmp/proofs/fixture.foreign/imports.o
	"$snek" prove --json --unproved --image image fixture >result.json || fail "native replacement"
	[ ! -e .tmp/proofs/fixture-unproved.axioms ] || fail "stale hosted assumptions"
	.tmp/proofs/fixture-unproved >actual
	printf '42\n' | diff -u - actual
fi
sed -i 's/value + 1/value + 2/' "$crate/link.c"
build 44 --hosted --unproved
rebuilt
sed -i 's/both drivers/the two drivers/' "$list"
build 44 --hosted --unproved
rebuilt

# A quoted include may be a symlink outside the source folder. The bytes
# Clang puts into the object must affect both caches.
echo '#define OFFSET 2' >offset.h
ln -s ../../offset.h "$crate/abi.h"
sed -i '1i #include "abi.h"
        s/value + 2/value + OFFSET/' "$crate/link.c"
build 44 --hosted --unproved
rebuilt
echo '#define OFFSET 3' >offset.h
build 46 --hosted --unproved
rebuilt
mv "$crate/link.c" "$crate/saved.c"
ln -s saved.c "$crate/link.c"
refuse 'hosted foreign input is a symlink.*link.c'
rm "$crate/link.c"
mv "$crate/saved.c" "$crate/link.c"

# A manifest-selected Cargo driver, including a sibling path dependency.
sed -i '1i hosted = true' "$manifest"
sed -i 's|^c = .*|drivers = ["rattle/fixture/driver/Cargo.toml"]|' "$manifest"
build 42 --executable
conditional
rebuilt
echo unrelated >unrelated
ln -s unrelated result
build 42 --unproved
reused
sed -i 's/wrapping_mul(2)/wrapping_mul(3)/' "$crate/driver/src/lib.rs"
build 63 --unproved
rebuilt
sed -i 's/u32 = 1/u32 = 2/' "$crate/offset/src/lib.rs"
build 66 --unproved
rebuilt
ln -s ../../driver "$crate/offset/src/link"
refuse 'hosted driver input is a symlink.*src/link'
rm "$crate/offset/src/link"

cp "$original/snek.toml" "$manifest"
mv "$list" saved
refuse "can't read .*fixture/imports.axioms"
sed 's/fixture_add/other_symbol/' saved >"$list"
refuse 'hosted imports.axioms.*other contracts'
mv saved "$list"
sed -i 's/fn(u32) -> u32/fn(u32) -> u64/' "$manifest"
refuse 'fixture::foreign::add declaration differs from the committed hosted foreign ABI'
sed '/^\[foreign.hosted.imports\]/a "fixture::foreign::extra" = "extra"
     /^\[foreign.hosted.signatures\]/a "fixture::foreign::extra" = "fn(u32) -> u32"' "$original/snek.toml" >"$manifest"
refuse 'unused .* mapping.*fixture::foreign::extra'
sed '/fixture::foreign::double/d' "$original/snek.toml" >"$manifest"
sed '/^axiom .*::double/,$d' "$original/imports.axioms" | sed '$d' >"$list"
refuse 'unmapped hosted foreign import fixture::foreign::double'
cp "$original/imports.axioms" "$list"
cp "$original/snek.toml" "$manifest"
sed -i 's/fixture_double/no_such_symbol/' "$crate/link.c"
refuse 'undefined (reference|symbol).*fixture_double'
sed -i '1i hosted = true' "$manifest"
sed -i '/^c = /d' "$manifest"
refuse 'needs c or drivers'
sed -i '/^\[foreign.hosted\]/,$d' "$manifest"
refuse 'hosted = true.*foreign'
