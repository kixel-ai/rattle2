#!/usr/bin/env bash
# mir.sh [PROGRAM...]
#
# Proves the programs we translate with the pinned Rattle, or only these, and rewrites what `just ci` compares: their MIR
# and interfaces, the inputs, the interpreter's answers and our Rust. With $MIR_TO, it writes them to that folder instead,
# and no Rust.
set -euo pipefail

cd "$(dirname "$0")/.."
to=${MIR_TO:-}
programs=("$@")
if [ $# = 0 ]; then mapfile -t programs < <(rattle/crates.sh); fi
rattle/sandbox.sh --offline --proofs python3 -I /ours/steps.py mirtext
for program in "${programs[@]}"; do
	sources=$(rattle/sources.sh "$program")
	mapfile -t folders < <(rattle/crates.sh "$program")
	rattle/prove.sh --executable "${folders[@]/#/rattle/}"
	folder=${folders[-1]}
	libraries=("${folders[@]::${#folders[@]}-1}")
	out=${to:-rattle}/$folder/mir
	mkdir -p "$out"
	cases=rattle/$folder/cases.py
	if [ ! -e "$cases" ]; then cases=rattle/cases.py; fi
	python3 -I "$cases" >"$out/cases.txt"
	mapfile -t lists < <(python3 -I -c 'import sys, tomllib
config = tomllib.load(open(sys.argv[1], "rb"))
for name in ("shown", "exports", "interpreted"): print(*config.get(name, []))' "generated/$program/mir2rs.toml")
	# The sandbox could plant links in its folders, so we never open a file there. The results come through a pipe, and
	# go only to files with these names.
	rattle/sandbox.sh --offline --proofs /ours/print.sh "$folder" "${libraries[*]}" "${lists[@]}" <"$out/cases.txt" | awk -v out="$out" '
		/^== / { file = ""; if ($2 ~ /^(shown|program)\.mir$|^[a-z_]+\.txt$/ && $2 != "cases.txt") file = out "/" $2; next }
		file { print > file }'
	echo "$sources" >"$out/sources.sha256"
	if [ ! "$to" ]; then cargo run -q -p mir2rs -- "generated/$program/mir2rs.toml"; fi
done
