#!/usr/bin/env bash
# hosted.sh [--check]
#
# Writes the MIR of rattle/hosted/example and the source of its shims to mir2llvm/tests/shims, whose tests need no Rattle. With
# --check, it fails if they aren't what is there. It runs our tools as Rattle compiles them, which is only for x86-64 Linux.
set -euo pipefail

cd "$(dirname "$0")/.."
to=mir2llvm/tests/shims
rattle/sandbox.sh --offline --proofs bash -euc '
	python3 -I /ours/hosted/make.py
	python3 -Ic "import sys; sys.path.insert(0, \"/ours\"); import steps; steps.make_on_compiler(\"join\", \"/ours/corpus/join/src/main.rt\", steps.compiler_labels())"
	python3 -I /ours/hosted/pack.py hosted_example /ours/hosted/example/src/main.rt hosted_example::run hosted_example::unsupported' >&2
# Only a pipe leaves the sandbox.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
rattle/sandbox.sh --offline --read-proofs cat /proofs/hosted_example.hosted.json >"$work/example.json"
rattle/sandbox.sh --offline --read-proofs cat /proofs/hosted_example.shims.rs >"$work/example.rs"
# As `just fix` has it.
rustfmt --edition 2024 "$work/example.rs"
if [ "${1:-}" = --check ]; then
	for file in example.json example.rs; do cmp "$work/$file" "$to/$file"; done
else
	cp "$work"/example.{json,rs} "$to"
fi
