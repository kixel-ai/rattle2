#!/usr/bin/env bash
# prove.sh [--executable | --tests | --unproved] FOLDER...
#
# Proves crates of Rattle, each a folder with src/, specs/ and proofs/. A crate can use the standard library and those
# before it. If the last one is a program, with a src/main.rt, it gets a verdict, and .tmp/proofs/NAME.mir is the MIR that
# the verdict covers. With --executable, .tmp/proofs/NAME is the program. A crate that hasn't changed isn't proved again.
#
# With --tests, the last one is a library, whose #[test] functions are proved with it, and run. With --unproved, nothing
# is proved, and .tmp/proofs/NAME-unproved is the program.
set -euo pipefail

words=() folders=()
for word; do
	if [[ $word = --* ]]; then
		words+=("$word")
	else
		folder=$(realpath -e "$word")
		words+=("${folder##*/}")
		# Rattle sees nothing else in the folder.
		for part in src specs lemmas proofs; do
			if [ -e "$folder/$part" ]; then folders+=(--ro-bind "$folder/$part" "/crates/${folder##*/}/$part"); fi
		done
	fi
done
exec "$(dirname "$0")/sandbox.sh" --offline --proofs "${folders[@]}" python3 -I /ours/steps.py prove "${words[@]}"
