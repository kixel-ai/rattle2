#!/usr/bin/env bash
# format.sh [FILE | FOLDER]...
#
# Fails if `just fix` would change these, or without any, the files that aren't as on origin/main. It formats a copy of just those.
set -euo pipefail

cd "$(dirname "$0")/.."
if [ $# = 0 ]; then
	found=$(just/changed.sh files)
else
	found=
	for it in "$@"; do
		own=$(git -c core.quotePath=false ls-files -co --exclude-standard -- "$it")
		[ -n "$own" ] || { echo "Git has no file $it, and none below it" >&2 && exit 1; }
		found+=$own$'\n'
	done
fi
files=()
while read -r it; do
	# A deleted file is still among the changed ones.
	if [ -f "$it" ]; then files+=("$it"); fi
done < <(sort -u <<<"$found")
[ ${#files[@]} != 0 ] || { echo "no file changed" && exit; }

mkdir -p .tmp
copy=$(mktemp -d .tmp/format.XXXXXX)
trap 'rm -rf "$copy"' EXIT
# By flake.nix, treefmt finds the root. The others say how to format.
mapfile -t rules < <(git ls-files -- flake.nix '*.editorconfig' '*rustfmt.toml')
printf '%s\0' "${rules[@]}" "${files[@]}" | sort -zu | xargs -0 cp -P --parents -t "$copy"
git -C "$copy" init -q
git -C "$copy" add -Af
(cd "$copy" && treefmt --quiet --no-cache)
git -C "$copy" diff --exit-code || { echo "\`just fix\` makes these changes" >&2 && exit 1; }
