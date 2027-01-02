#!/usr/bin/env bash
# stage.sh mirtext | corpus | random | fuzz | operators
#
# Stage mirtext alone, both MIR readers, both readers and the random program generator, both readers and the interpreter, or the
# program that runs MIR's operators in Rattle's interpreter.
set -euo pipefail
cd "$(dirname "$0")/../.."
sandbox=(rattle/sandbox.sh --offline --empty-home --proofs)
stage=(python3 -I /ours/corpus/helpers.py "$1")
if [ "$(uname -m)" = x86_64 ]; then
	exec "${sandbox[@]}" "${stage[@]}"
fi

# Ask the same plan that prints proved packages for a current native mirtext.
# Only the tool crosses into the sandbox. Corpus inputs never leave it.
mkdir -p .tmp
work=$(mktemp -d .tmp/generator.XXXXXX)
trap 'rm -rf "$work"' EXIT
rattle/helpers.sh >"$work/hashes"
rattle/snek.sh stage-printers "$(awk '$2 == "mirtext" {print $1}' "$work/hashes")" "$(awk '$2 == "interpret" {print $1}' "$work/hashes")" "$work"
stage=("${sandbox[@]}" --ro-bind "$PWD/$work/mirtext" /mirtext --ro-bind "$PWD/$work/interpret" /interpret "${stage[@]}")
case $1 in
random) program=random_program ;;
operators) program=operators ;;
*)
	"${stage[@]}" <"$work/hashes"
	exit
	;;
esac

# Only the MIR of a pinned program crosses to the host for LLVM.
"${stage[@]}" <"$work/hashes" >"$work/program.json"
nix develop .#llvm --command cargo run -q -p mir2llvm --example hosted -- \
	--program "$work/program.json" "$program::main" 1 "$work/$program"
# Publish the finished binary under sandbox.sh's lock. Don't leave an x86-64 cache key for it.
exec 7>.tmp/proofs.lock
flock 7
rm -f ".tmp/proofs/$program.key"
mv -T "$work/$program" ".tmp/proofs/$program"
