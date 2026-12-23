#!/usr/bin/env bash
# run.sh
#
# Tries to prove the pinned standard library for pointers of 32 bits, and rewrites catalog.txt with what stands in the way.
# README.md explains it. All of it happens in copies that this deletes: a proof with a patched compiler, logic or library
# justifies no code. What each step took goes to stderr.
set -euo pipefail

cd "$(dirname "$0")/../.."
source rattle/pin.sh
ours=$PWD/rattle/stdlib32

work=$(mktemp -d "$RATTLE_CACHE/work.XXXXXX")
trap 'rm -rf "$work"' EXIT

apply() { patch --quiet --fuzz=0 --strip=1 --directory="$1" <"$ours/$2.patch"; }
build() { rattle/sandbox.sh --offline --build "$work/$1" --ro-bind "$STDLIB" /stdlib "${@:3}" /ours/stdlib32/build.sh "$2"; }

round() { rattle/sandbox.sh --offline --build "$1" "$2" "$3" /stdlib python3 -I /ours/stdlib32/round.py "$4"; }

# try NAME COMPILER LOGIC [PATCH]...
#
# Proves the library, with these patches, by the compiler of a checkout, with the logic in a folder. What it refuses is
# the result, so that doesn't stop us.
try() {
	local name=$1 compiler=$2 logic=$3 it
	cp -r "$work/$compiler" "$work/$name"
	for it in "${@:4}"; do apply "$work/$name" "$it"; done
	mkdir "$work/$name/stdlib"
	cp -r "$logic"/{logic,logic.hashes,checked_logic} "$work/$name/rattle/build/stage2/rattle" "$work/$name/stdlib"
	round "$work/$name" --bind "$work/$name/stdlib" library >"$work/$name.txt" 2>&1 || {
		cat "$work/$name.txt" >&2
		return 1
	}
	sed -n "s/^ .* s  /$name: &/p" "$work/$name.txt" >&2
}

# What a round accepted and refused, and why, without the times.
results() {
	sed -n '/: accepted$/p; /: refused$/p; /^error: /{/^error: the .* step of /d; N; p}; /^    goal /p' "$1"
}

cp -r "$RATTLE_CACHE/src" "$work/source"
rm -rf "$work/source/rattle/build"
# Only this needs the network.
rattle/sandbox.sh --build "$work/source" /ours/fetch.sh

# Two compilers: one that prints a census, and one whose `usize` has 32 bits. They can share the image, which has AnTT.
for it in census narrow; do
	cp -r "$work/source" "$work/$it"
	apply "$work/$it" "$it"
done
build narrow compile &
narrow=$!
build census compile
build census image
build census link
wait "$narrow"
for it in antt.shims rattle.imports; do cmp "$work"/{census,narrow}/rattle/build/stage2/$it; done
cp -r "$work/census/rattle/build/cargo" "$work/narrow/rattle/build/cargo"
build narrow link

mkdir "$work/logic"
cp "$work/narrow/rattle/build/stage2/rattle" "$work/logic/rattle"
round "$work/narrow" --bind "$work/logic" logic

jobs=()
try 64-bit census "$STDLIB" &
jobs+=($!)
try unpatched narrow "$work/logic" &
jobs+=($!)
try atomics narrow "$work/logic" atomics &
jobs+=($!)
try nonzero narrow "$work/logic" atomics nonzero &
jobs+=($!)
for it in "${jobs[@]}"; do wait "$it"; done
round "$work/source" --ro-bind "$STDLIB" controls >"$work/controls-64.txt" 2>&1
round "$work/nonzero" --bind "$work/nonzero/stdlib" controls >"$work/controls-32.txt" 2>&1

grep -E '^(any|word|atomic|static|async)[a-z+]* ' "$work/64-bit.txt" >"$work/census.txt"
{
	echo "# Functions by crate, and whether their theorems hold at any width or only at 64 bits, with the reason"
	awk '{ sub("::.*", "", $2); print $2, $1 }' "$work/census.txt" | LC_ALL=C sort | uniq -c
	printf '\n# Those that hold only at 64 bits\n'
	grep -v '^any ' "$work/census.txt" | LC_ALL=C sort
	printf '\n# What our programs have of those, and of their own\n'
	python3 -I rattle/stdlib32/reach.py "$work/census.txt"
	printf '\n# 32 bits, with the library as it is\n'
	results "$work/unpatched.txt"
	printf '\n# 32 bits, with atomics.patch\n'
	results "$work/atomics.txt"
	printf '\n# 32 bits, with atomics.patch and nonzero.patch\n'
	results "$work/nonzero.txt"
	printf '\n# The controls, with the pinned compiler and library\n'
	results "$work/controls-64.txt"
	printf '\n# The controls, at 32 bits with both patches\n'
	results "$work/controls-32.txt"
} >"$work/catalog.txt"
cp "$work/catalog.txt" "$ours/catalog.txt"
