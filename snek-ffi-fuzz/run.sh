#!/usr/bin/env bash
# run.sh [ARGUMENT...]
#
# Runs the fuzzer in the dev shell of the solvers, with what the languages need from outside of it. Rattle's compiler and interpreter
# are only staged on Linux. It takes no `quest gate`, so that a task can call it: `just fuzz-ffi` has one.
#
# `run.sh --test` instead runs its tests that put a bug into a binding, which it has to find.
set -euo pipefail

cd "$(dirname "$0")/.."
if [ "$(uname -s)" != Linux ] || ! rattle/snek.sh toolchain --can-prove; then
	echo "error: this stages Rattle's compiler with bwrap, so it needs x86-64 or ARM64 Linux" >&2
	exit 1
fi
rattle/snek.sh toolchain
rattle/corpus/stage.sh fuzz
pins=$(rattle/snek.sh pins)
eval "$pins"
export STDLIB
FUZZ_CC=$(command -v cc)
FUZZ_CXX=$(command -v c++)
FUZZ_NODE=$(command -v node)
FUZZ_PYTHONS=$(nix build --no-link --print-out-paths "$PWD#pythons")
FUZZ_ASAN=$(snek-ffi/asan.sh)
export FUZZ_CC FUZZ_CXX FUZZ_NODE FUZZ_PYTHONS FUZZ_ASAN
if [ "${1:-}" = --test ]; then
	exec nix develop .#tv --command nix/with-llvm.sh cargo test -q -p snek-ffi-fuzz -- --ignored
fi
cargo build -q -p snek-ffi-fuzz
exec nix develop .#tv --command nix/with-llvm.sh "${CARGO_TARGET_DIR:-target}/debug/snek-ffi-fuzz" "$@"
