#!/usr/bin/env bash
# migrate.sh FROM TO [--rust] [--dep CRATE | --on CONDITION | --off CONDITION]...
#
# Turns the Rust crate FROM, a folder with a src/, into the new crate TO of native Rattle, as far as that is mechanical:
# it copies FROM/src, and then gives Rattle's own errors back to `migrate`, until that has nothing more to change. It
# prints what is left. That may still not compile, and none of it is proven until `just prove` passes.
#
# With --rust, it only resolves conditions and leaves out tests, and keeps the rest in Rattle's dialect of Rust: overflow and a
# bad index panic, and types need no `Drop`. Most files are then proven memory-safe as they are, but may still panic.
# It marks only the files directly in src/, so mark one in src/bin/ or below a `mod` with braces by hand.
#
# Each --dep is the folder of a crate of native Rattle that FROM uses, such as an earlier TO, after those that it uses
# itself. They are proven with TO, and stay as they are. If TO is in rattle/, its new `snek.toml` names them.
set -euo pipefail

from=$(realpath -e "$1")
to=$(realpath -m "$2")
shift 2
deps=() conditions=() rust=
while [ $# -gt 0 ]; do
	if [ "$1" = --rust ]; then rust=yes && shift && continue; fi
	if [ $# = 1 ]; then echo "error: $1 needs a value" >&2 && exit 1; fi
	case $1 in
	--dep) deps+=("$(realpath -e "$2")") ;;
	*) conditions+=("$1" "$2") ;;
	esac
	shift 2
done
cd "$(dirname "$0")/.."

ours=$(realpath rattle)/
names=()
if [[ $to = "$ours"* ]]; then
	for dep in "${deps[@]}"; do
		if [[ $dep != "$ours"* ]]; then echo "error: $dep isn't in rattle/, as $to is" >&2 && exit 1; fi
		names+=("${dep#"$ours"}")
	done
fi

cargo build -q --manifest-path migrate/Cargo.toml
migrate() { cargo run -q --manifest-path migrate/Cargo.toml -- "$@"; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

migrate strip "$from/src" "$to/src" "${conditions[@]}"
if [ "$rust" ]; then
	# The modules inside of these are in the dialect too. The root is only if it has code, since Rattle then takes the crate to do
	# any IO, and a crate that may not can't call it.
	for file in "$to"/src/*.rt; do
		case ${file##*/} in lib.rt | main.rt) grep -Eq '^\s*((pub|const|unsafe)\b.*)?\b(fn|impl|struct|enum|trait)\b' "$file" || continue ;; esac
		sed -i '1i #![dialect(Rust)]\n' "$file"
	done
else
	# It exits with 3 if there is nothing to change.
	migrate drops "$to" || [ $? = 3 ]
fi
mkdir -p "$to/proofs"
if [ ! -e "$to/proofs/Lib.antt" ]; then
	echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"$to/proofs/Lib.antt"
fi

# `snek` refuses proofs in rattle/ without it.
if [[ $to = "$ours"* ]] && [ ! -e "$to/snek.toml" ]; then
	{
		echo 'deps = ['
		for name in "${names[@]}"; do echo "  \"$name\","; done
		echo ']'
	} >"$to/snek.toml"
fi

# Rattle prints only its first errors, and a bound may need another one where it is used. Each turn adds a bound or makes
# a cast exact, so this ends.
while ! rattle/snek.sh prove --raw "${deps[@]}" "$to" >"$work/log" 2>&1; do
	if [ "$rust" ]; then cat "$work/log" >&2 && echo "error: the rest of $to is up to you" >&2 && exit 1; fi
	changed=
	for step in bounds casts; do
		status=0 uses=()
		if [ $step = bounds ]; then uses=("${deps[@]}"); fi
		migrate "$step" "$to" "${uses[@]}" <"$work/log" 2>"$work/$step" || status=$?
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
echo "Rattle proves $to${rust:+, which may still panic}"
