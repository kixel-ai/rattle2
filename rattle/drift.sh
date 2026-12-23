#!/usr/bin/env bash
# Lists the files in rattle/ported.txt that changed on moq's main since we ported them, and fails if any did. Each line
# there is the commit that we ported from, the file's Git hash at it, and its path.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Git's hashes are in its trees, so this downloads no files.
git init -q --bare "$work"
git -C "$work" fetch -q --depth 1 --filter=blob:none https://github.com/moq-dev/moq main
latest=$(git -C "$work" rev-parse FETCH_HEAD)

drifted=0
while read -r commit ported path; do
	now=$(git -C "$work" ls-tree --object-only FETCH_HEAD -- "$path")
	if [ "$now" != "$ported" ]; then
		drifted=1
		if [ -z "$now" ]; then
			echo "$path is gone"
		else
			echo "$path changed: https://github.com/moq-dev/moq/compare/$commit...$latest"
		fi
	fi
done <rattle/ported.txt
if [ "$drifted" = 0 ]; then
	echo "nothing that we ported has changed at $latest"
fi
exit "$drifted"
