#!/usr/bin/env bash
# File-backed curl stub for rattle/test.sh and rattle/test_external.sh.
# Serves public GET/HEAD reads and create-only R2 PUT uploads from its own folder.
set -euo pipefail
dir=$(dirname "$0")
echo "$*" >>"$dir/log"
url=${!#}
key=${url%%\?*}
key=${key##*/}
is_head=0
upload=""
out=/dev/null
while [ $# -gt 0 ]; do
	case "$1" in
	--head) is_head=1 ;;
	--upload-file)
		upload=$2
		shift
		;;
	--output)
		out=$2
		shift
		;;
	--config)
		# Drain curl's stdin credential line so the parent's write succeeds.
		cat >/dev/null
		shift
		;;
	esac
	shift
done
if [ -n "$upload" ]; then
	if [ -f "$dir/$key" ]; then
		printf 412
	else
		cp "$upload" "$dir/$key"
		printf 200
	fi
elif [ "$is_head" = 1 ]; then
	if [ -f "$dir/$key" ]; then printf 200; else printf 404; fi
else
	if [ ! -f "$dir/$key" ]; then
		printf 404
	else
		if [ "$out" != /dev/null ]; then cp "$dir/$key" "$out"; fi
		printf 200
	fi
fi
