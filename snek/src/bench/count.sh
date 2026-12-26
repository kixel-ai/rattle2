# shellcheck shell=bash
#
# Runs in the sandbox, and only `snek` starts it: VALGRIND ENTRIES
#
# Counts the instructions of a program for one pass and for none, and prints a line for each entry: the program, the entry,
# the passes, their cost, that of none, and the total of the answers.
set -euo pipefail
valgrind=$1 entries=$2
install -m 755 /programs/0 /tmp/program

# `swole sim` counts with Callgrind too.
count() {
	"$valgrind" --command-line-only=yes --tool=callgrind --dump-line=no --enable-debuginfod=no --main-stacksize=16777216 \
		--callgrind-out-file=/dev/null /tmp/program "/cases/$1.txt" "$1" "$2" >/tmp/total 2>/tmp/said || {
			cat /tmp/said >&2
			return 1
		}
	sed -n 's/^.*Collected : \([0-9]*\)$/\1/p' /tmp/said
}

for ((entry = 0; entry < entries; entry++)); do
	idle=$(count "$entry" 0)
	cost=$(count "$entry" 1)
	echo "0 $entry 1 $cost $idle $(cat /tmp/total)"
done >/proofs/measured
