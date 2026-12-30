#!/usr/bin/env bash
# run.sh ARGUMENT... [-- ARGUMENT...]...
#
# Runs the fuzzer with the solvers, once for the arguments between each `--`, all in one dev shell. --tier2 also needs Rattle's compiler
# and interpreter, which only Linux can stage. It takes no `quest gate`, so that a task can call it: `just fuzz-mir` has one.
set -euo pipefail

cd "$(dirname "$0")/.."
for argument in "$@"; do
	[ "$argument" = --tier2 ] || continue
	if [ "$(uname -s)" != Linux ] || ! rattle/snek.sh toolchain --can-prove; then
		echo "error: --tier2 stages Rattle's compiler with bwrap, so it needs x86-64 or ARM64 Linux" >&2
		exit 1
	fi
	rattle/snek.sh toolchain
	rattle/corpus/stage.sh fuzz
	pins=$(rattle/snek.sh pins)
	eval "$pins"
	export STDLIB
	break
done
cargo build -q -p mir2llvm-fuzz
# with-llvm.sh, as the AddressSanitizer of Darwin's own clang can stall before main.
# shellcheck disable=SC2016 # The inner shell expands these.
exec nix develop .#tv --command nix/with-llvm.sh bash -euc '
	fuzz=$1
	shift
	run=()
	for argument in "$@" --; do
		if [ "$argument" != -- ]; then
			run+=("$argument")
			continue
		fi
		"$fuzz" "${run[@]}"
		run=()
	done
' run.sh "${CARGO_TARGET_DIR:-target}/debug/mir2llvm-fuzz" "$@"
