#!/usr/bin/env bash
# test_runner.sh [SCRIPT...]
#
# Tests rattle/snek_runner, the default runner on each proving host. Compare its answers
# with Rust on the same receipts, then run any requested scripts with it.
set -euo pipefail
unset SNEK_SEED_CACHE

cd "$(dirname "$0")/.."
work=$(mktemp -d)
compare=$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/snek-compare.XXXXXX")
trap 'rm -rf "$work" "$compare"' EXIT

# Build it once for all that runs below.
given=${SNEK_BIN:-}
SNEK_BIN=$(rattle/snek.sh --binary prove)
export SNEK_BIN
rattle/snek.sh toolchain
if [ "$(uname -m)" != x86_64 ]; then rattle/snek.sh prove snek_runner native_ffi >"$work/foreign"; fi
mkdir -p "$compare/snek"
cache=${XDG_CACHE_HOME:-$HOME/.cache}/snek
# Private Owns is erased from MIR. The package must still see it when
# a dependency's macro writes the impl, and refuse an unresolved target.
(
	unset CARGO_MANIFEST_DIR
	git init -q --template= "$work/macro"
	mkdir "$work/macro/rattle"
	cp -r rattle/{history,lock_free} "$work/macro/rattle/"
	cd "$work/macro"
	printf 'rattle/** -text\n' >.gitattributes
	printf 'repository = "kixel-ai/snek"\n' >snek.toml
	impl=rattle/history/src/lib.rt
	cp "$impl" original
	sed '/^unsafe impl Owns for Prefix {$/,/^}$/ {
		s/^unsafe impl/macro_rules! prefix_owns { () => { unsafe impl/
		s/^}$/} }; } prefix_owns!();/
	}' original >"$impl"
	grep -q 'prefix_owns!();' "$impl"
	"$SNEK_BIN" prove --write lock_free
	hash=$(head -c64 rattle/lock_free/mir/rpkg.sha256)
	zstd -dc "$cache/mir/$hash.rpkg.zst" | jq -e '.interface.private_owns | index("history::Prefix") != null' >/dev/null
	sed 's/^unsafe impl Owns for Prefix {/use self::Prefix as Alias; unsafe impl Owns for Alias {/' original >"$impl"
	if "$SNEK_BIN" prove --write lock_free >refusal 2>&1; then exit 1; fi
	grep -Fq "history: can't resolve the Owns target \`Alias\`" refusal
)
# Keep the same receipts and objects through both reads. A collector can otherwise
# evict a hosted build between them. The store replaces objects by rename.
(
	flock -s 9
	cp -a --reflink=auto "$cache/steps" "$compare/snek/steps"
	cp -al "$cache/objects" "$cache/unpacked" "$compare/snek/"
) 9<"$cache/opening"
for dir in rattle git runners mir; do
	ln -s "$cache/$dir" "$compare/snek/$dir"
done
mkdir "$compare/snek/unsafe-rust-runner"
cp -a --reflink=auto "$compare/snek/steps" "$compare/snek/unsafe-rust-runner/steps"
for dir in objects unpacked; do ln -s "../$dir" "$compare/snek/unsafe-rust-runner/$dir"; done
XDG_CACHE_HOME=$compare rattle/snek.sh status --unsafe-rust-runner --json >"$work/marked.json"
arch=ARM64
if [ "$(uname -m)" = x86_64 ]; then arch=x86-64; fi
warning="unverified ($arch rust override)"
jq -e --arg warning "$warning" '.runner_warning == $warning and (.crates | type == "array")' "$work/marked.json" >/dev/null
jq -S .crates "$work/marked.json" >"$work/rust.json"
XDG_CACHE_HOME=$compare rattle/snek.sh status --json | jq -S . >"$work/rattle.json"
diff "$work/rust.json" "$work/rattle.json"
if [ "$arch" = ARM64 ]; then
	jq -e '[.[] | select(.target == "mir" and (.crate == "rattle/native_ffi" or .crate == "rattle/snek_runner"))]
		| length == 2 and all(.[]; .foreign_image_unchecked and .status == "conditional" and has("list") and (.axioms | length > 0))' "$work/rattle.json" >/dev/null
fi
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
# A system binary on macOS may be universal. This executable has the right
# architecture but speaks the CLI instead of the runner protocol.
wrong=$(type -P false)
if [ "$(uname -s)" = Darwin ]; then wrong=${SNEK_BIN:?}; fi
if rattle/snek.sh status --runner "$wrong" snek_plan >"$work/failed" 2>&1; then exit 1; fi
# A hosted record must coexist with native tests without taking the runner
# out of status. An explicitly selected failing runner must still fail it.
if [ "$arch" = x86-64 ]; then rattle/snek.sh prove --tests thiserror >"$work/native"; fi
nix/with-llvm.sh rattle/snek.sh prove --hosted --tests thiserror >"$work/hosted"
rattle/snek.sh status thiserror >"$work/both"
if [ "$arch" = x86-64 ]; then grep -Fq 'x86_64-linux: tested (Rattle' "$work/both"; fi
grep -Fq 'mir2llvm-hosted: tested (mir2llvm)' "$work/both"
if rattle/snek.sh status --runner "$wrong" thiserror >"$work/failed" 2>&1; then exit 1; fi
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
	if XDG_CACHE_HOME=$work/own rattle/snek.sh prove $publish --runner "$wrong" snek_ledger >"$work/refused" 2>&1; then exit 1; fi
	grep -qF 'refusing --write and --upload' "$work/refused"
done
SNEK_RUNNER=$wrong XDG_CACHE_HOME=$work/own rattle/snek.sh status snek_key >/dev/null
# The native runner takes verified receipts from a read-only SNEK_SEED_CACHE for both status and prove. None of them stays in the
# local cache and no pass rests on them, so that no later run publishes them, and one that publishes refuses SNEK_SEED_CACHE.
seed="${XDG_CACHE_HOME:-$HOME/.cache}/snek"
mkdir -p "$work/seeded/snek" "$work/seeded-prove/snek"
for dir in git rattle runners; do
	ln -s "$seed/$dir" "$work/seeded/snek/$dir"
	ln -s "$seed/$dir" "$work/seeded-prove/snek/$dir"
done
rattle/snek.sh status --json snek_key | jq -S . >"$work/snek_key.json"
SNEK_SEED_CACHE="$seed" XDG_CACHE_HOME="$work/seeded" \
	rattle/snek.sh status --json snek_key | jq -S . | diff "$work/snek_key.json" -
[ -z "$(ls "$work/seeded/snek/steps")" ]
[ -n "$(ls "$work/seeded/snek/objects")" ]
SNEK_SEED_CACHE="$seed" XDG_CACHE_HOME="$work/seeded-prove" \
	rattle/snek.sh prove snek_key >"$work/seeded_prove.out" 2>"$work/seeded_prove.err"
if grep -qE '^passed ' "$work/seeded_prove.err"; then exit 1; fi
[ -z "$(ls "$work/seeded-prove/snek/steps")" ]
[ -z "$(ls "$work/seeded-prove/snek/checked" 2>/dev/null)" ]
[ -n "$(ls "$work/seeded-prove/snek/objects")" ]
XDG_CACHE_HOME="$work/seeded-prove" rattle/snek.sh status --json snek_key >"$work/unseeded.json"
jq -e 'all(.[]; .status != "proven")' "$work/unseeded.json" >/dev/null
# What the Rust decided is no seed, whatever links name it.
mkdir -p "$work/other/unsafe-rust-runner"
ln -s "$work/other/unsafe-rust-runner" "$work/harmless"
for refused in "$work/harmless" "$work/other/unsafe-rust-runner/" "$work/nowhere"; do
	if SNEK_SEED_CACHE="$refused" XDG_CACHE_HOME="$work/seeded" rattle/snek.sh status snek_key >"$work/refused" 2>&1; then exit 1; fi
	grep -qF 'SNEK_SEED_CACHE' "$work/refused"
done
# What Git is told of another repository, as a hook is, changes nothing of a crate with foreign code.
git init -q --template= "$work/repository"
rattle/snek.sh status --json snek_runner >"$work/foreign.json"
GIT_DIR="$work/repository/.git" GIT_WORK_TREE="$work/repository" GIT_INDEX_FILE="$work/repository/index" \
	rattle/snek.sh status --json snek_runner | diff "$work/foreign.json" -
if SNEK_SEED_CACHE="$seed" XDG_CACHE_HOME="$work/seeded" \
	rattle/snek.sh prove --write snek_key >"$work/refused" 2>&1; then exit 1; fi
grep -qF 'SNEK_SEED_CACHE refuses --write and --upload' "$work/refused"
# What the Rust proves here is marked, and the native runner takes none of it.
XDG_CACHE_HOME=$work/own rattle/snek.sh prove --unsafe-rust-runner snek_key >"$work/marked"
grep -qF "$warning" "$work/marked"
[ -n "$(ls "$work/own/snek/unsafe-rust-runner/steps")" ]
[ -z "$(ls "$work/own/snek/steps" 2>/dev/null)" ]
# The scripts may use more of `snek` than what proves.
if [ -z "$given" ]; then SNEK_BIN=$(SNEK_BIN='' rattle/snek.sh --binary test); fi
for it in "$@"; do "$it"; done
