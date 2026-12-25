#!/usr/bin/env bash
# run.sh PREFIX...: runs each program that programs.txt beside this lists, after these words, and prints what it said, its name and
# how it ended. check.rs sends this folder to whichever system the programs are for.
set -euo pipefail

cd "$(dirname "$0")"
# A script that check.rs wrote lacks it.
chmod +x ./*
while read -r name; do
	code=0
	# Only what the program itself can't stop takes this long.
	LD_LIBRARY_PATH=$PWD timeout 300 "$@" "$PWD/$name" >"$name.log" 2>&1 </dev/null || code=$?
	head -c 8000 "$name.log"
	printf '\n= %s %s\n' "$name" "$code"
done <programs.txt
