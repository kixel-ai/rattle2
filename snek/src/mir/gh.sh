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
--disable*)
	# curl's public GitHub Release path, for rattle/test.sh.
	asset=${!#}
	asset=${asset#https://github.com/*/*/releases/download/}
	asset=${asset%%\?*}
	if [ ! -f "$asset" ]; then echo 404 && exit; fi
	while [ "$1" != --output ]; do shift; done
	if [ "$2" != /dev/null ]; then cp "$asset" "$2"; fi
	echo 200
	;;
*) exit 2 ;;
esac
