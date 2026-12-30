#!/usr/bin/env bash
# self_host.sh OUTPUT [REFERENCE]
#
# Tests that the ARM64 compiler can be built again byte for byte. It proves nothing about the compiler or about any program.
#
# It writes the packages to OUTPUT/packages, and compares them with REFERENCE, the `packages.sha256` that this wrote on another host
# from the same commit. Then it builds the compiler from them twice, as OUTPUT/first and OUTPUT/second, which have to be the same file.
# The second build has a longer temporary folder, a Cargo home and a target folder of its own, and the toolchain's own Cargo without
# a wrapper. So it takes nothing from a build cache.
# Run it in the shell that `bootstrap-arm64.sh` needs. Two hosts of different systems never give the same compiler, only the same packages.
set -euo pipefail

[ $# = 1 ] || [ $# = 2 ] || {
	echo "usage: $0 OUTPUT [REFERENCE]" >&2; exit 2
}
mkdir -p "$1"
output=$(realpath "$1")
reference=
# Read now, as it may be the file that this run replaces.
if [ $# = 2 ]; then
	reference=$(<"$2")
	[ -n "$reference" ] || {
		echo "error: $2 is empty" >&2; exit 1
	}
fi
cd "$(dirname "$0")/.."
toolchain=$(dirname "$(command -v rustc)")
[ -x "$toolchain/cargo" ] || {
	echo "error: no cargo beside $toolchain/rustc" >&2; exit 1
}

rm -rf "$output"/{packages,packages.sha256,first,second,first.log,second.log}
rattle/packages.sh "$output/packages" >&2
(cd "$output/packages" && sha256sum ./*) >"$output/packages.sha256"
cat "$output/packages.sha256"
if [ -n "$reference" ]; then
	diff - "$output/packages.sha256" <<<"$reference" || {
		echo "error: the packages differ from those of $2" >&2; exit 1
	}
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/first" "$work/in-a-longer-folder/second"
# At once, as most of a build is one thread of rustc. Each has a log, which it shows if it fails.
build() {
	rattle/bootstrap-arm64.sh "$output/packages" "$output/$1" >"$output/$1.log" 2>&1 || {
		cat "$output/$1.log" >&2; return 1
	}
	grep -E '^[0-9a-f]{64} ' "$output/$1.log"
}
TMPDIR=$work/first build first &
first=$!
status=0
(
	unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC_WRAPPER CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER
	export PATH=$toolchain:$PATH TMPDIR=$work/in-a-longer-folder/second
	export CARGO_HOME=$TMPDIR/cargo CARGO_TARGET_DIR=$TMPDIR/target
	build second
) || status=$?
wait "$first" || status=$?
[ "$status" = 0 ] || exit "$status"
cmp "$output/first" "$output/second" || {
	echo "error: two builds of the compiler from the same packages differ" >&2; exit 1
}
echo "the same compiler twice"
