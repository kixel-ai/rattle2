#!/usr/bin/env bash
# test_runner.sh [SCRIPT...]
#
# Tests rattle/snek_runner, the default runner on x86-64 Linux. It tries both axioms about its C, has a
# planner lie to it about crates that Rattle proves, and compares what it says of every crate here with what the Rust says. Then it
# runs these with it, such as rattle/test.sh.
set -euo pipefail
unset SNEK_SEED_CACHE

cd "$(dirname "$0")/.."
work=$(mktemp -d)
compare=$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/snek-compare.XXXXXX")
trap 'rm -rf "$work" "$compare"' EXIT

cc -std=c23 -g -O1 -Wall -Wextra -Werror -fsanitize=address,undefined -fno-sanitize-recover=all \
	-o "$work/process_test" rattle/snek_runner/process_test.c
"$work/process_test"

rattle/snek.sh toolchain
# Compare like-for-like snapshots, on the file system of the cache, whose files are linked. The bootstrap must never write to the native store.
mkdir -p "$compare/snek"
cp -a --reflink=auto "${XDG_CACHE_HOME:-$HOME/.cache}/snek/steps" "$compare/snek/steps"
for dir in rattle git runners objects unpacked; do
	ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/$dir" "$compare/snek/$dir"
done
mkdir "$compare/snek/unsafe-rust-runner"
cp -a --reflink=auto "$compare/snek/steps" "$compare/snek/unsafe-rust-runner/steps"
for dir in objects unpacked; do ln -s "../$dir" "$compare/snek/unsafe-rust-runner/$dir"; done
XDG_CACHE_HOME=$compare rattle/snek.sh status --unsafe-rust-runner --json >"$work/marked.json"
jq -e '.runner_warning == "unverified (x86-64 rust override)" and (.crates | type == "array")' "$work/marked.json" >/dev/null
jq -S .crates "$work/marked.json" >"$work/rust.json"
XDG_CACHE_HOME=$compare rattle/snek.sh status --json | jq -S . >"$work/rattle.json"
diff "$work/rust.json" "$work/rattle.json"
# The same answer with each receipt checked again.
XDG_CACHE_HOME=$compare rattle/snek.sh status --json | jq -S . | diff "$work/rust.json" -
# Missing setup must never pick the Rust silently. A manually named program must actually run.
mkdir -p "$work/cache/snek"
# External pins are read-only Git checkouts. Share them so the missing-setup
# fixture can remove its temporary cache without trying to delete their files.
ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/git" "$work/cache/snek/git"
ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/rattle" "$work/cache/snek/rattle"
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
if rattle/snek.sh status --runner "$(type -P false)" snek_plan >"$work/failed" 2>&1; then exit 1; fi
# A hosted record must coexist with native tests without taking the runner
# out of status. An explicitly selected failing runner must still fail it.
rattle/snek.sh prove --tests thiserror >"$work/native"
nix/with-llvm.sh rattle/snek.sh prove --hosted --tests thiserror >"$work/hosted"
rattle/snek.sh status thiserror >"$work/both"
grep -Fq 'x86_64-linux: tested (Rattle' "$work/both"
grep -Fq 'mir2llvm-hosted: tested (mir2llvm)' "$work/both"
if rattle/snek.sh status --runner "$(type -P false)" thiserror >"$work/failed" 2>&1; then exit 1; fi
grep -Fq 'the runner' "$work/failed"
# On an empty cache the Rust proves a hosted harness and the crates below it for itself, and the native runner takes none of that.
mkdir -p "$work/hosted-own/snek"
for dir in git rattle runners; do ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/$dir" "$work/hosted-own/snek/$dir"; done
XDG_CACHE_HOME=$work/hosted-own nix/with-llvm.sh rattle/snek.sh prove --hosted --tests fanout >"$work/hosted"
grep -Fq 'fanout: tested (mir2llvm)' "$work/hosted"
if grep -F ': proven' "$work/hosted"; then exit 1; fi
XDG_CACHE_HOME=$work/hosted-own rattle/snek.sh status --json fanout history >"$work/isolated.json"
jq -e 'all(.[]; .target != "mir" or .status != "proven")' "$work/isolated.json" >/dev/null
# Neither the Rust nor another program publishes what it decided here, and an old variable picks nothing.
mkdir -p "$work/own/snek"
for dir in git rattle runners; do ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/$dir" "$work/own/snek/$dir"; done
for publish in "--write" "--write --upload"; do
	# shellcheck disable=SC2086 # These are two flags.
	if XDG_CACHE_HOME=$work/own rattle/snek.sh prove $publish --unsafe-rust-runner snek_ledger >"$work/refused" 2>&1; then exit 1; fi
	grep -qF 'refuses --write and --upload' "$work/refused"
	# shellcheck disable=SC2086
	if XDG_CACHE_HOME=$work/own rattle/snek.sh prove $publish --runner "$(type -P false)" snek_ledger >"$work/refused" 2>&1; then exit 1; fi
	grep -qF 'refusing --write and --upload' "$work/refused"
done
SNEK_RUNNER=$(type -P false) XDG_CACHE_HOME=$work/own rattle/snek.sh status snek_key >/dev/null
# A fresh local cache imports verified receipts from a read-only SNEK_SEED_CACHE through the native runner,
# for both status and prove, and publishing refuses SNEK_SEED_CACHE.
seed="${XDG_CACHE_HOME:-$HOME/.cache}/snek"
mkdir -p "$work/seeded/snek" "$work/seeded-prove/snek"
for dir in git rattle runners; do
	ln -s "$seed/$dir" "$work/seeded/snek/$dir"
	ln -s "$seed/$dir" "$work/seeded-prove/snek/$dir"
done
rattle/snek.sh status --json snek_key | jq -S . >"$work/snek_key.json"
SNEK_SEED_CACHE="$seed" XDG_CACHE_HOME="$work/seeded" \
	rattle/snek.sh status --json snek_key | jq -S . | diff "$work/snek_key.json" -
[ -n "$(ls "$work/seeded/snek/steps")" ]
[ -n "$(ls "$work/seeded/snek/objects")" ]
SNEK_SEED_CACHE="$seed" XDG_CACHE_HOME="$work/seeded-prove" \
	rattle/snek.sh prove snek_key >"$work/seeded_prove.out" 2>"$work/seeded_prove.err"
if grep -qE '^passed ' "$work/seeded_prove.err"; then exit 1; fi
[ -n "$(ls "$work/seeded-prove/snek/steps")" ]
[ -n "$(ls "$work/seeded-prove/snek/objects")" ]
if SNEK_SEED_CACHE="$seed" XDG_CACHE_HOME="$work/seeded" \
	rattle/snek.sh prove --write snek_key >"$work/refused" 2>&1; then exit 1; fi
grep -qF 'SNEK_SEED_CACHE refuses --write and --upload' "$work/refused"
# What the Rust proves here is marked, and the native runner takes none of it.
XDG_CACHE_HOME=$work/own rattle/snek.sh prove --unsafe-rust-runner snek_key >"$work/marked"
grep -qF 'unverified (x86-64 rust override)' "$work/marked"
[ -n "$(ls "$work/own/snek/unsafe-rust-runner/steps")" ]
[ -z "$(ls "$work/own/snek/steps" 2>/dev/null)" ]
if [ -z "${SNEK_BIN:-}" ]; then
	cargo build -q --target-dir "${CARGO_TARGET_DIR:-$PWD/.tmp/targets/setup}" -p snek --bin snek
	SNEK_BIN="${CARGO_TARGET_DIR:-$PWD/.tmp/targets/setup}/debug/snek"
fi
SNEK_WORKER="$(realpath "$SNEK_BIN")" cargo test -q --target-dir "${CARGO_TARGET_DIR:-$PWD/.tmp/targets/setup}" -p snek --bin snek runner:: -- --ignored
SNEK_BIN="$SNEK_BIN" rattle/test_for_tests.sh
rattle/test_library.sh
for it in "$@"; do "$it"; done
