#!/usr/bin/env bash
# packages.sh OUTPUT
#
# Writes what an ARM64 bundle is bootstrapped from to this folder: the MIR of the pinned compiler and of our tools, as packages for
# `mir2llvm`, the source of the compiler's Rust shims, and the hashes of the tools' sources. No proof covers any of it. It takes the
# pinned bundle of this host. `self_host.sh` tests that ARM64 Linux and ARM64 macOS write the same bytes.
set -euo pipefail

[ $# = 1 ] || {
	echo "usage: $0 OUTPUT" >&2; exit 2
}
mkdir -p "$1"
output=$(realpath "$1")
cd "$(dirname "$0")/.."
rattle/snek.sh toolchain
pins=$(rattle/snek.sh pins)
eval "$pins"

work=$(mktemp -d "$RATTLE_CACHE/work.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work"/{tools,export,tmp,home}
if [ -e "$STDLIB/hosted_mir" ]; then
	cp "$STDLIB"/{join,hosted_mir} "$work/tools"
else
	rattle/sandbox.sh --offline --empty-home --ro-bind "$STDLIB" /stdlib --bind "$work/tools" /proofs bash -euo pipefail -c '
		python3 -I /ours/hosted/make.py
		python3 -I -c "import sys; sys.path.insert(0, \"/ours\"); import steps; steps.make_on_compiler(\"join\", \"/ours/corpus/join/src/main.rt\", steps.compiler_labels())"'
fi
if [ "$(uname -s):$(uname -m)" = Darwin:arm64 ]; then
	# macOS has no bwrap. The compiler export still stages every generated file under this run's work directory,
	# and the pinned Rattle source and tools are read-only inputs.
	RATTLE_STDLIB="$STDLIB" RATTLE_TOOLS="$work/tools" RATTLE_EXPORT="$work/export" RATTLE_OUT="$output" \
		RATTLE_SOURCE="$RATTLE_CACHE/src" HOME="$work/home" TMPDIR="$work/tmp" CARGO_HOME="$work/home/cargo" \
		python3 -I rattle/hosted/compiler.py
else
	rattle/sandbox.sh --offline --empty-home --ro-bind "$STDLIB" /stdlib --ro-bind "$work/tools" /tools --bind "$work/export" /export \
		--bind "$output" /out python3 -I /ours/hosted/compiler.py
fi
rattle/helpers.sh >"$output/helpers.sha256"
(cd "$output" && sha256sum ./*)
