# shellcheck shell=bash
#
# Runs in the sandbox, and only `snek` starts it: PROGRAMS ENTRIES
#
# Prints the same as count.sh for each program, with nanoseconds. The programs take turns, so that what else this host does
# slows all of them, and the least of their times counts.
set -euo pipefail
programs=$1 entries=$2 rounds=10
# A pass has to last long beside the clock and the start of a process, which takes about a millisecond.
least=20000

# run PROGRAM ENTRY PASSES: sets `took`, in microseconds
run() {
	local start=${EPOCHREALTIME/./}
	"/programs/$1" /cases.txt "$2" "$3" >/tmp/total
	took=$((${EPOCHREALTIME/./} - start))
}

for ((entry = 0; entry < entries; entry++)); do
	passes=1
	while run 0 "$entry" "$passes" && ((took < least)); do passes=$((passes * 2)); done
	cost=() idle=() total=()
	for ((round = 0; round < rounds; round++)); do
		for ((it = 0; it < programs; it++)); do
			run "$it" "$entry" 0
			if ((round == 0 || took < idle[it])); then idle[it]=$took; fi
			run "$it" "$entry" "$passes"
			if ((round == 0 || took < cost[it])); then cost[it]=$took; fi
		done
	done
	for ((it = 0; it < programs; it++)); do
		run "$it" "$entry" 1
		echo "$it $entry $passes $((cost[it] * 1000)) $((idle[it] * 1000)) $(cat /tmp/total)"
	done
done >/proofs/measured
