#!/usr/bin/env bash
# stage.sh mirtext | corpus | random | fuzz | operators
#
# Stage mirtext alone, both MIR readers, both readers and the random program generator, both readers and the interpreter, or the
# program that runs MIR's operators in Rattle's interpreter.
set -euo pipefail
cd "$(dirname "$0")/../.."
stage=(rattle/sandbox.sh --offline --proofs python3 -I /ours/corpus/helpers.py "$1")
if [ "$(uname -m)" = x86_64 ]; then
	exec "${stage[@]}"
fi

case $1 in
random) program=random_program ;;
operators) program=operators ;;
*)
	rattle/helpers.sh | "${stage[@]}"
	exit
	;;
esac

# Only the MIR of a pinned program crosses to the host for LLVM. Never build or run corpus inputs here.
mkdir -p .tmp
work=$(mktemp -d .tmp/generator.XXXXXX)
trap 'rm -rf "$work"' EXIT
rattle/helpers.sh | "${stage[@]}" >"$work/program.json"
nix develop .#llvm --command cargo run -q -p mir2llvm --example hosted -- \
	--program "$work/program.json" "$program::main" 1 "$work/$program"
# Publish the finished binary under sandbox.sh's lock. Don't leave an x86-64 cache key for it.
exec 7>.tmp/proofs.lock
flock 7
rm -f ".tmp/proofs/$program.key"
mv -T "$work/$program" ".tmp/proofs/$program"
