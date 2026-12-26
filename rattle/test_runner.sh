#!/usr/bin/env bash
# test_runner.sh [SCRIPT...]
#
# Tests rattle/snek_runner, the default runner on x86-64 Linux. It tries both axioms about its C, has a
# planner lie to it about crates that Rattle proves, and compares what it says of every crate here with what the Rust says. Then it
# runs these with it, such as rattle/test.sh.
set -euo pipefail

cd "$(dirname "$0")/.."
# Exercise the default, even in a shell that asks for the Rust.
unset SNEK_RUNNER
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

cc -std=c23 -g -O1 -Wall -Wextra -Werror -fsanitize=address,undefined -fno-sanitize-recover=all \
	-o "$work/process_test" rattle/snek_runner/process_test.c
"$work/process_test"

rattle/snek.sh toolchain
SNEK_RUNNER=rust rattle/snek.sh status --json >"$work/rust.json"
rattle/snek.sh status --json >"$work/rattle.json"
diff "$work/rust.json" "$work/rattle.json"
# The same answer with each receipt checked again.
rattle/snek.sh status --json | diff "$work/rust.json" -
# Missing setup must never pick the Rust silently. A manually named program must actually run.
mkdir "$work/cache"
ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/rattle2" "$work/cache/rattle2"
for command in status check prove; do
	if XDG_CACHE_HOME=$work/cache rattle/snek.sh "$command" snek_plan >"$work/missing" 2>&1; then exit 1; fi
	grep -qF 'snek toolchain' "$work/missing"
done
# Damage only private copies of the program, after a successful look.
cp -r "${XDG_CACHE_HOME:-$HOME/.cache}/snek/runners" "$work/cache/snek/"
XDG_CACHE_HOME=$work/cache rattle/snek.sh status snek_plan >/dev/null
for program in "$work/cache/snek/runners"/*/snek_runner; do
	chmod u+w "$program"
	printf X >>"$program"
done
if XDG_CACHE_HOME=$work/cache rattle/snek.sh status snek_plan >"$work/missing" 2>&1; then exit 1; fi
grep -qF 'the runner or its states changed' "$work/missing"
if SNEK_RUNNER=$(type -P false) rattle/snek.sh status snek_plan >"$work/failed" 2>&1; then exit 1; fi
cargo test -q -p snek --bin snek runner:: -- --ignored
for it in "$@"; do "$it"; done
