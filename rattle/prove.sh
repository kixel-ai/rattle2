#!/usr/bin/env bash
# prove.sh [--proofs-in PROOFS] [--executable | --library | --tests | --unproved | --trial [--only PREFIX]...] FOLDER...
# prove.sh [--proofs-in PROOFS] [--unproved] (--foreign | --image FILE [--axiom PATH]...) FOLDER...
#
# Proves crates of Rattle, each a folder with src/, specs/ and proofs/. A crate can use the standard library and those
# before it. If the last one is a program, with a src/main.rt, it gets a verdict, and .tmp/proofs/NAME.mir is the MIR that
# the verdict covers. With --executable, .tmp/proofs/NAME is the program. With --library, only its src/lib.rt is proved, as
# for a crate above it. A crate that hasn't changed isn't proved again.
#
# With --tests, the last one is a library, whose #[test] functions are proved with it, and run. With --unproved, nothing
# is proved, and .tmp/proofs/NAME-unproved is the program.
#
# A program that calls foreign code takes two runs, with the link of that code between them, as in native_ffi.sh. The first,
# with --foreign, writes .tmp/proofs/NAME.foreign for that link. The second, with --image, gives the program that is joined to
# its result a verdict, which rests on the contracts that --axiom allows. .tmp/proofs/NAME.axioms lists those.
#
# With --trial, it only looks for open goals in the last one, or with --only in its functions whose names start so and not in
# those that they call. That is fast, proves nothing, and touches no proof.
#
# Two of these take turns, unless one has a folder of its own for its outputs. It gets a copy of what .tmp/proofs already
# has of the same crates. Whoever names that folder deletes it.
set -euo pipefail

words=() folders=() step=prove outputs=(--proofs)
while [ $# -gt 0 ]; do
	word=$1
	shift
	case $word in
	--proofs-in) outputs=(--proofs-in "$1") && shift ;;
	--trial) step=trial outputs=(--trials) ;;
	--only | --axiom) words+=("$word" "$1") && shift ;;
	--image) words+=(--image) folders+=(--ro-bind "$(realpath -e "$1")" /image) && shift ;;
	--*) words+=("$word") ;;
	*)
		folder=$(realpath -e "$word")
		words+=("${folder##*/}")
		# Rattle sees nothing else in the folder.
		for part in src specs lemmas proofs; do
			if [ -e "$folder/$part" ]; then folders+=(--ro-bind "$folder/$part" "/crates/${folder##*/}/$part"); fi
		done
		;;
	esac
done
exec "$(dirname "$0")/sandbox.sh" --offline "${outputs[@]}" "${folders[@]}" python3 -I /ours/steps.py "$step" "${words[@]}"
