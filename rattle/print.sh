#!/usr/bin/env bash
# print.sh FOLDER LIBRARIES SHOWN EXPORTS INTERPRETED CALLS
#
# Runs in the sandbox. The folders are in rattle/, and each list has spaces between: of the folders of our crates that are
# translated with this one, and then of functions. CALLS is one function or none. Runs the proven crate, and prints the MIR that its verdict covers and what
# its public items ask of a caller. Each result goes to stdout after a line with its name. The MIR of each function that the
# interpreter runs goes to a file beside the proofs, for `interpret.sh`.
set -euo pipefail

exec 3>&1 >&2
folder=$1
crate=${folder##*/}
read -ra libraries <<<"$2"
read -ra shown <<<"$3"
read -ra exports <<<"$4"
read -ra interpreted <<<"$5"
calls=$6
work=$(mktemp -d)
cd /proofs
# What it prints is in calls.txt too.
"./$crate" >/dev/null

./mirtext list "$crate.mir" >"$work/list.txt"
# How safe Rust makes a type that has an invariant, and reads it.
mapfile -t conversions < <(grep -E "^$crate::(.*::)?impl-(TryFrom|From)-.*::(try_)?from\$" "$work/list.txt" || true)
others=()
for library in "${libraries[@]}"; do others+=("${library##*/}" "/ours/$library/src/lib.rt" "${library##*/}.rti"); done
# What it exports of the crates that it uses.
used=()
for name in "${exports[@]}"; do [[ $name == "$crate"::* ]] || used+=("$name"); done
./mirtext interface "$crate" "/ours/$folder/src/main.rt" "$crate.expansion" "$crate.rti" "${others[@]}" -- "${used[@]}" >"$work/interface.txt"
mapfile -t destructors < <(sed -n 's/^    drop "\(.*\)"$/\1/p' "$work/interface.txt")
{
	if [ ${#shown[@]} -gt 0 ]; then
		echo "== shown.mir"
		./mirtext print "$crate.mir" "${shown[@]}"
	fi
	echo "== program.mir"
	./mirtext program "$crate.mir" "${exports[@]}" "${conversions[@]}" "${destructors[@]}"
	echo "== interface.txt"
	cat "$work/interface.txt"
} >&3
for name in "${interpreted[@]}" ${calls:+"$calls"}; do ./mirtext slice "$crate.mir" "$name" "$crate.${name##*::}.slice"; done
