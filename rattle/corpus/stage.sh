#!/usr/bin/env bash
# stage.sh mirtext | corpus | random | fuzz
#
# Stage mirtext alone, both MIR readers, both readers and the random program generator, or both readers and the interpreter.
set -euo pipefail
cd "$(dirname "$0")/../.."
stage=(rattle/sandbox.sh --offline --proofs python3 -I /ours/corpus/helpers.py "$1")
if [ "$(uname -m)" = x86_64 ]; then
	exec "${stage[@]}"
fi

if [ "$1" != random ]; then
	rattle/helpers.sh | "${stage[@]}"
	exit
fi

# Only the pinned generator's MIR crosses to the host for LLVM. Never build or run corpus inputs here.
mkdir -p .tmp
work=$(mktemp -d .tmp/generator.XXXXXX)
trap 'rm -rf "$work"' EXIT
rattle/helpers.sh | "${stage[@]}" >"$work/program.json"
nix develop .#llvm --command cargo run -q -p mir2llvm --example hosted -- \
	--program "$work/program.json" random_program::main 1 "$work/random_program"
# Publish the finished binary under sandbox.sh's lock. Don't leave an x86-64 cache key for it.
exec 7>.tmp/proofs.lock
flock 7
rm -f .tmp/proofs/random_program.key
mv -T "$work/random_program" .tmp/proofs/random_program
