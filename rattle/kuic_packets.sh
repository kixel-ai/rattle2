#!/usr/bin/env bash
# Runs rattle/kuic_packets_script: what rattle/kuic_packets_out sends, a reader of the script's own checks, and two of rattle/kuic_conn talk
# through a network that loses, repeats, reorders and damages it, while a stranger sends too. An unproved build and Rattle's interpreter,
# which also stops at a wrong index or overflow, both have to print expected.txt. The build also runs more random connections.
#
# kuic_packets.sh [COUNT]: with this many of those, of each kind.
# kuic_packets.sh record: writes expected.txt, for you to read what changed.
# kuic_packets.sh bulk: times packets of one stream.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
script=rattle/kuic_packets_script
run() { rattle/sandbox.sh --offline --proofs /proofs/kuic_packets_script-unproved "$@"; }

mapfile -t crates < <(python3 -I "$script/crates.py")
mapfile -t local_crates < <(python3 -I "$script/crates.py" --local)
external_binds=()
external_sources=()
while IFS=$'\t' read -r name path; do
	external_binds+=(--ro-bind "$path" "/external/$name")
	external_sources+=("$path")
done < <(python3 -I "$script/crates.py" --bindings)
rattle/snek.sh prove --unproved "${external_sources[@]}" "${local_crates[@]/#/rattle/}" "$script"
case ${1-} in
bulk)
	run bulk
	exit
	;;
record) run >"$script/expected.txt" ;;
esac

run >"$work/native"
diff "$script/expected.txt" "$work/native"
rattle/sandbox.sh --offline --read-proofs "${external_binds[@]}" python3 -B /ours/kuic_packets_script/interpret.py "${crates[@]}" kuic_packets_script >"$work/interpreted" &
interpreter=$!
count=${1:-6000}
[[ $count == record ]] || run "$count" | grep '^\(chance\|conns\)/'
wait "$interpreter"
diff "$script/expected.txt" "$work/interpreted"
