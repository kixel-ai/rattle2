#!/usr/bin/env bash
# Sends with rattle/kuic_packets_out, and reads each datagram as the peer does: rattle/kuic_packets_script. An unproved build and Rattle's
# interpreter, which also stops at a wrong index or overflow, both have to print expected.txt. Then the build runs more random connections.
#
# kuic_packets.sh [COUNT]: with this many of those.
# kuic_packets.sh record: writes expected.txt, for you to read what changed.
# kuic_packets.sh bulk: times packets of one stream.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
script=rattle/kuic_packets_script
run() { rattle/sandbox.sh --offline --proofs /proofs/kuic_packets_script-unproved "$@"; }

mapfile -t crates < <(python3 -I "$script/crates.py")
rattle/snek.sh prove --unproved "${crates[@]/#/rattle/}" "$script"
case ${1-} in
bulk)
    run bulk
    exit
    ;;
record) run >"$script/expected.txt" ;;
esac

run >"$work/native"
diff "$script/expected.txt" "$work/native"
rattle/sandbox.sh --offline --read-proofs python3 -B /ours/kuic_packets_script/interpret.py "${crates[@]}" kuic_packets_script >"$work/interpreted"
diff "$script/expected.txt" "$work/interpreted"
count=${1:-6000}
[[ $count == record ]] || run "$count" | grep '^chance/'
