# shellcheck shell=bash
#
# Runs in the sandbox, and only `snek` starts it: KEPT COUNT OUTPUT... COMMAND...
#
# Runs the command, and prints how it ended and then each of the COUNT outputs, after its size and path. What the command
# prints goes to stderr. KEPT is a folder that comes back even if the command fails, and that /kept.tar has from before.
set -euo pipefail
exec 3>&1 >&2
kept=$1 count=$2
shift 2
outputs=("${@:1:count}")
shift "$count"

send() {
	echo "$(stat -Lc %s "$1") $2" >&3
	cat "$1" >&3
}

if [ -n "$kept" ] && [ -e /kept.tar ]; then tar -xf /kept.tar -C /; fi
# The environment that Rattle's Bazel rules give a proof.
export GLIBC_TUNABLES=glibc.malloc.top_pad=67108864:glibc.malloc.hugetlb=1:glibc.malloc.tcache_count=1000
status=0
"$@" 3>&- </dev/null || status=$?
echo "status $status" >&3
if [ -n "$kept" ]; then
	mkdir -p "$kept"
	tar -cf /tmp/kept.tar -C / "${kept#/}"
	send /tmp/kept.tar "$kept"
fi
if [ "$status" = 0 ]; then
	for output in "${outputs[@]}"; do send "$output" "$output"; done
fi
echo end >&3
