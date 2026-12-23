#!/usr/bin/env bash
# planted.sh [NAME...]
#
# Breaks a copy of the translator in one place at a time, and checks that the crates' tests see it. `mir2rs` has no other
# proof that those tests would find a mistake in it.
set -euo pipefail

cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# name | the crates that are tested | how the tests are built | file | what is there | what replaces it | what the failure says
planted='
arithmetic|spike boundary|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some(">")|left == right
precondition|spike boundary|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
field-offset|spike boundary|debug|emit.rs|"rt::put(start, {offset}, f{index}); "|"rt::put(start, {offset} + 1, f{index}); "|SIGSEGV
bounds|spike boundary|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|heap-buffer-overflow
leak|spike boundary|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
comb-float|comb|debug|ops.rs|format!("{a} - {b}")|format!("{b} - {a}")|left == right
comb-precondition|comb|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
comb-bounds|comb|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|heap-buffer-overflow
'

plant() {
	IFS='|' read -r name crates build file rule mistake message <<<"$1"
	copy=$work/$name
	mkdir -p "$copy"
	git ls-files -z -co --exclude-standard | xargs -0 cp --parents -t "$copy" 2>"$work/$name.missing" || true
	RULE=$rule MISTAKE=$mistake python3 -I - "$copy/mir2rs/src/$file" <<-'PY'
		import os, sys
		path, rule = sys.argv[1], os.environ["RULE"]
		text = open(path).read()
		assert text.count(rule) == 1, f"{path} has {text.count(rule)} of {rule}"
		open(path, "w").write(text.replace(rule, os.environ["MISTAKE"]))
	PY
	cd "$copy"
	export CARGO_TARGET_DIR=$copy/target
	configs=() arguments=(test --no-fail-fast --test interpreter)
	for crate in $crates; do
		configs+=("generated/$crate/mir2rs.toml")
		arguments+=(-p "$crate")
	done
	cargo run -q -p mir2rs -- "${configs[@]}"
	if [ "$build" = asan ]; then
		cargo=mir2rs/tests/asan.sh
	else
		cargo=cargo
	fi
	"$cargo" "${arguments[@]}" --no-run
	if "$cargo" "${arguments[@]}" >"$work/$name.log" 2>&1; then
		echo "$name: no test saw it"
		return 1
	fi
	if ! grep -qF "$message" "$work/$name.log"; then
		echo "$name: the tests failed for another reason"
		tail -n 40 "$work/$name.log"
		return 1
	fi
	echo "$name: seen, as '$message'"
}

names=" $* "
jobs=()
while IFS= read -r line; do
	if [ -z "$line" ] || { [ $# -gt 0 ] && [[ $names != *" ${line%%|*} "* ]]; }; then continue; fi
	(plant "$line") >"$work/${line%%|*}.out" 2>&1 &
	jobs+=("$!:${line%%|*}")
done <<<"$planted"
failed=0
for job in "${jobs[@]}"; do
	wait "${job%%:*}" || {
		failed=1
		tail -n 60 "$work/${job#*:}.out"
	}
	grep ": seen" "$work/${job#*:}.out" || true
done
exit "$failed"
