#!/usr/bin/env bash
# run.sh PREFIX...: runs each program that programs.txt beside this lists, after these words, and prints what it said, its name and
# how it ended. check.rs sends this folder to whichever system the programs are for.
set -euo pipefail

cd "$(dirname "$0")"
# A script that check.rs wrote lacks it.
chmod +x ./*
while read -r name; do
	code=0
	marker="$PWD/$name.no-debugger"
	rm -f "$marker"
	# Only what the program itself can't stop takes this long.
	LD_LIBRARY_PATH=$PWD MIR2LLVM_NO_DEBUGGER="$marker" timeout 300 "$@" "$PWD/$name" >"$name.log" 2>&1 </dev/null || code=$?
	head -c 8000 "$name.log"
	if [ "$code" -eq 127 ] && [ -f "$marker" ]; then
		rm -f "$marker"
		printf '\n= %s no-debugger\n' "$name"
	else
		rm -f "$marker"
		printf '\n= %s %s\n' "$name" "$code"
	fi
done <programs.txt
