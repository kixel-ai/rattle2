#!/usr/bin/env bash
# run.sh
#
# Tries to prove the pinned standard library for pointers of 32 bits, and rewrites catalog.txt with what stands in the way.
# README.md explains it. All of it happens in copies that this deletes: a proof with a patched compiler, logic or library
# justifies no code. What each step took goes to stderr.
set -euo pipefail

cd "$(dirname "$0")/../.."
# `snek inspect wide` reads it at the end.
rattle/snek.sh fetch >&2
pins=$(rattle/snek.sh pins)
eval "$pins"
ours=$PWD/rattle/stdlib32

work=$(mktemp -d "$RATTLE_CACHE/work.XXXXXX")
trap 'rm -rf "$work"' EXIT

# The sandbox could plant links in the folders that it writes to. So we patch a checkout before the sandbox gets it, and
# then neither open nor copy a file there: the sandbox does.

# checkout NAME [PATCH]...
checkout() {
	local it
	cp -r "$work/source" "$work/$1"
	for it in "${@:2}"; do patch --quiet --fuzz=0 --strip=1 --directory="$work/$1" <"$ours/$it.patch"; done
}

# build CHECKOUT STEP [OPTION]...
build() { rattle/sandbox.sh --offline --build "$work/$1" --ro-bind "$STDLIB" /stdlib "${@:3}" /ours/stdlib32/build.sh "$2"; }

# compiler CHECKOUT TO copies its compiler to a file.
compiler() {
	rattle/sandbox.sh --offline --build "$work/$1" cat build/stage2/rattle >"$2"
	chmod +x "$2"
}

# round CHECKOUT (--bind | --ro-bind) STDLIB STEP runs round.py.
round() { rattle/sandbox.sh --offline --build "$work/$1" "$2" "$3" /stdlib python3 -I /ours/stdlib32/round.py "$4"; }

# try NAME COMPILER LOGIC [PATCH]...
#
# Proves the library, with these patches, by the compiler of a checkout, with the logic in a folder. What it refuses is
# the result, so that doesn't stop us.
try() {
	local name=$1 from=$2 logic=$3
	checkout "$name" "${@:4}"
	mkdir "$work/$name.stdlib"
	compiler "$from" "$work/$name.stdlib/rattle"
	rattle/sandbox.sh --offline --ro-bind "$logic" /logic --bind "$work/$name.stdlib" /stdlib \
		cp -r /logic/{logic,logic.hashes,checked_logic} /stdlib
	round "$name" --bind "$work/$name.stdlib" library >"$work/$name.txt" 2>&1 || {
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

# Two compilers: one that prints a census, and one whose `usize` has 32 bits. They can share the image, which has AnTT.
checkout census census
checkout narrow narrow
# Only this needs the network.
rattle/sandbox.sh --build "$work/census" /ours/fetch.sh
build narrow compile &
narrow=$!
build census compile
build census image
build census link
wait "$narrow"
build narrow link --ro-bind "$work/census" /census

mkdir "$work/logic"
compiler narrow "$work/logic/rattle"
round narrow --bind "$work/logic" logic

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
round source --ro-bind "$STDLIB" controls >"$work/controls-64.txt" 2>&1
round nonzero --bind "$work/nonzero.stdlib" controls >"$work/controls-32.txt" 2>&1

grep -E '^(any|left-out|word|atomic|static|async)[a-z+]* ' "$work/64-bit.txt" >"$work/census.txt"
{
	echo "# Functions by crate, and whether its theorem has them at any width, only at 64 bits (with the reason), or leaves them out"
	awk '{ sub("::.*", "", $2); print $2, $1 }' "$work/census.txt" | LC_ALL=C sort | uniq -c
	printf '\n# Those that hold only at 64 bits\n'
	grep -Ev '^(any|left-out) ' "$work/census.txt" | LC_ALL=C sort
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
# It fails if it finds other functions of the library in our programs than the new catalog has.
rattle/snek.sh inspect wide --catalog "$work/catalog.txt" >&2
cp "$work/catalog.txt" "$ours/catalog.txt"
