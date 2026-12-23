#!/usr/bin/env bash
# Fetches the repositories that third_party.tsv pins into .tmp/third-party/src: a name in labels, a repository, a commit
# and the module's folder in it. They are code we don't trust, so nothing of them runs here. patch.py then copies the programs
# that read stdin, with input of ours.
set -euo pipefail

cd "$(dirname "$0")/../.."
work=.tmp/third-party
mkdir -p "$work/src"
while IFS=$'\t' read -r name repository commit _; do
	folder=$work/src/$name
	if [ "$(cat "$work/$name.commit" 2>/dev/null)" = "$commit" ]; then continue; fi
	rm -rf "$folder" "$work/new" "$work/$name.commit"
	git init -q "$work/new"
	git -C "$work/new" fetch -q --depth 1 "https://github.com/mikekelly/$repository" "$commit"
	git -C "$work/new" checkout -q FETCH_HEAD
	rm -rf "$work/new/.git"
	mv -T "$work/new" "$folder"
	echo "$commit" >"$work/$name.commit"
done <rattle/corpus/third_party.tsv
python3 -I rattle/corpus/patch.py
