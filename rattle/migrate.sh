#!/usr/bin/env bash
# migrate.sh FROM TO [--on CONDITION | --off CONDITION]...
#
# Turns the Rust crate FROM, a folder with a src/, into the new crate TO of native Rattle, as far as that is mechanical:
# it copies FROM/src, and then gives Rattle's own errors back to `migrate`, until that has nothing more to change. It
# prints what is left. That may still not compile, and none of it is proven until prove.sh passes.
set -euo pipefail

from=$(realpath -e "$1")
to=$(realpath -m "$2")
shift 2
cd "$(dirname "$0")/.."

cargo build -q -p migrate
migrate() { cargo run -q -p migrate -- "$@"; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

migrate strip "$from/src" "$to/src" "$@"
# It exits with 3 if there is nothing to change.
migrate drops "$to" || [ $? = 3 ]
mkdir -p "$to/proofs"
if [ ! -e "$to/proofs/Lib.antt" ]; then
	echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"$to/proofs/Lib.antt"
fi

# Rattle prints only its first errors, and a bound may need another one where it is used. Each turn adds a bound or makes
# a cast exact, so this ends.
while ! rattle/prove.sh "$to" >"$work/log" 2>&1; do
	changed=
	for step in bounds casts; do
		status=0
		migrate "$step" "$to" <"$work/log" 2>"$work/$step" || status=$?
		case $status in
		0) changed=yes ;;
		3) ;;
		*) cat "$work/$step" >&2 && exit 1 ;;
		esac
		tail -1 "$work/$step"
		# The places in the log are now old.
		if [ "$changed" ]; then break; fi
	done
	if [ ! "$changed" ]; then
		cat "$work/log" "$work/bounds" "$work/casts" >&2
		echo "error: the rest of $to is up to you" >&2
		exit 1
	fi
done
echo "Rattle proves $to"
