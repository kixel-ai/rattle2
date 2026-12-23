#!/usr/bin/env bash
# mir.sh [FOLDER]
#
# Proves the spike, the boundary crate, the comb filter, the wait core and kongest with the pinned Rattle, and rewrites what `just ci` compares: their MIR and
# interfaces, the inputs, the interpreter's answers and our Rust. With a folder, it writes them there instead, and no Rust.
set -euo pipefail

to=${1:-}
cd "$(dirname "$0")/.."
sources=$(rattle/sources.sh)
rattle/prove.sh --executable rattle/spike
rattle/prove.sh --executable rattle/clock rattle/boundary
rattle/prove.sh --executable rattle/comb
rattle/prove.sh --executable rattle/wait
rattle/prove.sh --executable rattle/kio rattle/rand_pcg rattle/kongest rattle/kongest/facade
rattle/sandbox.sh --offline --proofs python3 -I /ours/steps.py mirtext
# Where each crate is in generated/ and in rattle/, and our crates that are translated with it.
for line in 'spike spike' 'boundary boundary' 'comb comb' 'wait wait' 'kongest kongest/facade kio rand_pcg kongest'; do
	read -r crate folder libraries <<<"$line"
	out=${to:-rattle}/$folder/mir
	mkdir -p "$out"
	cases=rattle/$folder/cases.py
	if [ ! -e "$cases" ]; then cases=rattle/cases.py; fi
	python3 -I "$cases" >"$out/cases.txt"
	mapfile -t lists < <(python3 -I -c 'import sys, tomllib
config = tomllib.load(open(sys.argv[1], "rb"))
for name in ("shown", "exports", "interpreted"): print(*config.get(name, []))' "generated/$crate/mir2rs.toml")
	# The sandbox could plant links in its folders, so we never open a file there. The results come through a pipe, and
	# go only to files with these names.
	rattle/sandbox.sh --offline --proofs /ours/print.sh "$folder" "$libraries" "${lists[@]}" <"$out/cases.txt" | awk -v out="$out" '
		/^== / { file = ""; if ($2 ~ /^(shown|program)\.mir$|^[a-z_]+\.txt$/ && $2 != "cases.txt") file = out "/" $2; next }
		file { print > file }'
	echo "$sources" >"$out/sources.sha256"
	if [ ! "$to" ]; then cargo run -q -p mir2rs -- "generated/$crate/mir2rs.toml"; fi
done
