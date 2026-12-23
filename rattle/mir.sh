#!/usr/bin/env bash
# Proves `spike` and `boundary` with the pinned Rattle, and rewrites what `just ci` compares: their MIR and interfaces,
# the inputs, the interpreter's answers and our Rust.
set -euo pipefail

cd "$(dirname "$0")/.."
crates=(spike boundary)
sources=$(rattle/sources.sh)

# Only the downloads need the network.
rattle/sandbox.sh bash -c 'cd /ours && bazel build --nobuild //mirtext //spike //boundary'
for crate in "${crates[@]}"; do
	out=rattle/$crate/mir
	mkdir -p "$out"
	python3 -I rattle/cases.py >"$out/cases.txt"
	mapfile -t lists < <(python3 -I -c 'import sys, tomllib
config = tomllib.load(open(sys.argv[1], "rb"))
for name in ("shown", "exports", "interpreted"): print(*config.get(name, []))' "generated/$crate/mir2rs.toml")
	# The sandbox could plant links in its folders, so we never open a file there. The results come through a pipe, and
	# go only to files with these names.
	rattle/sandbox.sh --offline /ours/print.sh "$crate" "${lists[@]}" <"$out/cases.txt" | awk -v out="$out" '
		/^== / { file = ""; if ($2 ~ /^(shown|program)\.mir$|^[a-z_]+\.txt$/ && $2 != "cases.txt") file = out "/" $2; next }
		file { print > file }'
	echo "$sources" >"$out/sources.sha256"
	cargo run -q -p mir2rs -- "generated/$crate/mir2rs.toml"
done
