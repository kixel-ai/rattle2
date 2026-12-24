#!/usr/bin/env bash
# What `snek` uses of GitHub's command line, for its tests, with the releases in folders beside this file. `log` has all calls, and
# `state` what each asset says of itself.
set -euo pipefail
cd "$(dirname "$0")"
echo "$*" >>log
case "$1 $2" in
"api "*)
	tag=${2##*/}
	[ -d "$tag" ] || { echo "gh: Not Found (HTTP 404)" >&2 && exit 1; }
	cd "$tag"
	for it in *.zst; do
		[ -e "$it" ] || continue
		printf '{"name":"%s","state":"%s","digest":"sha256:%s"}\n' "$it" "$(cat ../state)" "$(sha256sum "$it" | head -c 64)"
	done | paste -sd, | sed 's/.*/{"assets":[&]}/'
	;;
"release create") mkdir "$3" ;;
"release upload")
	tag=$3
	shift 5
	for it; do [ ! -e "$tag/$(basename "$it")" ] && cp "$it" "$tag"; done
	;;
"release download")
	tag=$3 to=$7 any=
	shift 7
	[ -d "$tag" ] || { echo "release not found" >&2 && exit 1; }
	while [ $# -gt 0 ]; do
		if [ -e "$tag/$2" ]; then cp "$tag/$2" "$to" && any=1; fi
		shift 2
	done
	[ "$any" ] || { echo "no assets match the file pattern" >&2 && exit 1; }
	;;
*) exit 2 ;;
esac
