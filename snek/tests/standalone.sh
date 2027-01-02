#!/usr/bin/env bash
# standalone.sh SNEK
#
# Tests this executable of `snek` in a repository that has none of our scripts, just a snek.toml and crates. On any host it gets
# the MIR of `spike` and translates that. Where `snek` proves, it also proves a crate there without Nix, `bwrap` or LLVM, and checks
# that an edit of what is bundled reaches the keys of the proof. Elsewhere it checks that `snek` refuses to prove.
#
# SNEK_STANDALONE_PROVE=0 tests a release archive without the proof or web toolchain.
set -euo pipefail
unset SNEK_SEED_CACHE

work=$(mktemp -d)
trap 'chmod -R u+w "$work" && rm -rf "$work"' EXIT
# A copy, as another check that builds the workspace replaces the one in `target/` meanwhile.
snek=$work/snek
cp "$1" "$snek"
cd "$(dirname "$0")/../.."
ours=$PWD
fail() {
	cat "$work/log" >&2 || true
	echo "FAIL: $*" >&2
	exit 1
}
says() { grep -qF -- "$1" "$work/log" || fail "it doesn't say: $1"; }
run() { "$snek" "$@" >"$work/log" 2>&1 || fail "snek $*"; }

# `cargo` sets it, and `snek` would take our repository for the one that it is in.
unset CARGO_MANIFEST_DIR
mkdir -p "$work/other/rattle"
cp -r rattle/{slab,slab_store,slab_c,slab_node,slab_node_raw,slab_py,slab_pyraw,spike} "$work/other/rattle"
cd "$work/other"
# This repository pins no original, and what a crate ports isn't in its MIR.
for crate in slab slab_store; do
	sed -i.old '/^# What it is a port of/,$d' "rattle/$crate/snek.toml" && rm "rattle/$crate/snek.toml.old"
done
git init -q
echo .tmp/ >.gitignore
printf 'rattle/** -text\n' >.gitattributes
printf 'repository = "kixel-ai/snek"\nmir-url = "https://mir.moq.dev"\n' >snek.toml

# Its sources are those that our MIR is of only if this `snek` prints as ours does.
run fetch spike
run rs emit spike --out "$work/rust"
grep -q 'pub fn sum_of' "$work/rust/api.rs" || fail "the Rust has no sum_of"
# What a package's build.rs compares, which needs no repository.
(cd "$work" && run rs translator-digest)
[ "$(head -n 1 "$work/log" | grep -cE '^[0-9a-f]{64}$')" = 1 ] || fail "it has no hash of its translator"
# It names the program behind a wrapper such as Nix's, which has to say the same.
"$(sed -n 2p "$work/log")" rs translator-digest | diff - "$work/log" >&2 || fail "it names another snek"
# The functions for C, Node and CPython are as we have them, over the runtime in this `snek`, so our proof is of these sources too.
run fetch slab slab_c slab_node slab_py
run ffi slab --lang c,node,python --out "$work/ffi"
# Those of `snek ffi` are only written in a run, and no look takes them for stale without that.
lists() {
	run list --stale
	diff - "$work/log" >&2 || fail "it lists other stale programs"
}
lists </dev/null
# Of no MIR, nobody can write them, which is no reason to call them fresh.
if XDG_CACHE_HOME=$work/none "$snek" list --stale >"$work/log" 2>&1; then fail "it knows what it can't write"; fi
says "can't tell whether the MIR of slab_c slab_node slab_py is stale"
# shellcheck disable=SC2016 # They quote a command.
says '`snek fetch slab`'
# An edit below makes them stale, with or without it. A merge can leave two sides of the same lines.
cp -r rattle "$work/rattle"
echo '// An edit.' >>rattle/slab/src/lib.rt
printf '%s\n' slab slab_c slab_node slab_py | lists
printf '%s\n' slab slab_c slab_node slab_py | XDG_CACHE_HOME=$work/none lists
cp "$work/rattle/slab/src/lib.rt" rattle/slab/src/lib.rt
for file in sources rpkg; do
	sums=rattle/slab_c/mir/$file.sha256
	sed 's/^[0-9a-f]/x/' "$sums" >"$work/theirs"
	git merge-file -q "$sums" /dev/null "$work/theirs" && fail "no conflict in $sums"
	grep -q '^<<<<<<< ' "$sums" || fail "no marker in $sums"
	echo slab_c | lists
	cp "$work/$sums" "$sums"
done
rm rattle/spike/mir/rpkg.sha256
echo spike | lists
cp "$work/rattle/spike/mir/rpkg.sha256" rattle/spike/mir/rpkg.sha256
lists </dev/null
diff -r rattle "$work/rattle" >&2 || fail "snek list --stale wrote to a crate"
# has PROGRAM CRATE...: whether its sources have these, which only this `snek` has.
has() {
	local program=$1 it
	shift
	for it in "$@"; do
		[ ! -e "rattle/$it" ] || fail "it wrote $it here"
		grep -q "  rattle/$it/src/lib.rt\$" "rattle/$program/mir/sources.sha256" || fail "the sources of $program lack $it"
	done
}
for it in slab_c slab_node slab_node_raw slab_py slab_pyraw; do
	# Generated FFI crates keep only their manifest, ABI axioms and MIR ledgers in Git.
	diff -r --exclude=mir --exclude=imports.axioms --exclude=snek.toml --exclude=src --exclude=specs --exclude=lemmas --exclude=proofs \
		"$work/ffi/rattle/$it" "rattle/$it" >"$work/log" || fail "it writes another $it than ours"
	diff -u <(sed '/^generated = /d' "$work/ffi/rattle/$it/snek.toml") <(sed '/^generated = /d' "rattle/$it/snek.toml") >"$work/log" || fail "it writes another $it manifest than ours"
	find "rattle/$it" -type f \( -name '*.rt' -o -name '*.antt' \) -print -quit >"$work/log"
	[ ! -s "$work/log" ] || fail "generated $it has committed Rattle source"
done
has slab_c ffi_free ffi_parked ffi_runtime history
has slab_node ffi_free ffi_runtime history napi_raw napi_values
has slab_py cpython cpython_glue cpython_raw cpython_values ffi_free ffi_runtime history
if "$snek" drift >"$work/log" 2>&1; then fail "a repository without ports has a drift"; fi
says 'none of these ports any file'

# Archive runners have no pinned LLVM or Binaryen. Local tests and the gate require both.
if [ "${SNEK_STANDALONE_PROVE:-1}" = 0 ]; then
	echo "Skipping snek js in the archive smoke test (requires LLVM 23 and Binaryen 133)"
else
	# A clean external repository with the bundled Rattle pin. Only Git and the requested target's
	# tools are on PATH. Even the Python wheels must be built without running Python.
	(
		mkdir -p "$work/pack/rattle/corpus" "$work/tools"
		cp -r rattle/{slab,slab_store,slab_c,slab_py,slab_pyraw} "$work/pack/rattle"
		cp snek.toml .gitignore "$work/pack"
		cd "$work/pack"
		cat >rattle/slab/Cargo.toml <<'TOML'
[package]
name = "external-slab"
version = "1.2.3"
license = "MIT"
repository = "https://example.org/project/slab"
TOML
		git init -q
		git add .
		git -c user.name=test -c user.email=test@example.com -c commit.gpgSign=false -c core.hooksPath=/dev/null commit -qm bindings
		for tool in git opt llc llvm-ar llvm-link llvm-nm ld.lld wasm-ld wasm-opt; do
			ln -s "$(command -v "$tool")" "$work/tools/$tool"
		done
		ln -s "${MIR2LLVM_CLANG:-$(command -v clang)}" "$work/tools/clang"
		unset MIR2LLVM_CLANG
		PATH="$work/tools" run ffi pack slab --lang c,python,web --target linux-arm64 --out "$work/dist"
		jq -e --arg head "$(git rev-parse HEAD)" '
			.source_commit == $head and .version == "1.2.3" and .cargo_name == "external-slab" and
			(.rattle_commit | test("^[0-9a-f]{8,40}$")) and (.artifacts | length == 5)
		' "$work/dist/metadata.json" >/dev/null || fail "wrong standalone metadata"
		[ -s "$work/dist/slab-1.2.3-c.tar.gz" ] && [ -s "$work/dist/slab-web-1.2.3.tgz" ] || fail "missing standalone archive"
	)
	# Move this checkout's exact slab_store sources into a separate Git repository.
	# slab still needs the bundled record crate, and its proof names the external files by commit.
	(
		mkdir -p "$work/dependency/rattle" "$work/js/rattle" "$work/cache/snek"
		ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/mir" "$work/cache/snek/mir"
		export XDG_CACHE_HOME=$work/cache
		cd "$work/dependency"
		git init -q
		touch snek.toml
		cp -r "$work/other/rattle/slab_store" rattle/
		git add .
		git -c user.name=test -c user.email=test@example.com -c commit.gpgSign=false -c core.hooksPath=/dev/null commit -qm dependency
		rev=$(git rev-parse HEAD)
		export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=url.$PWD.insteadOf GIT_CONFIG_VALUE_0=https://example.com/dependency
		cd "$work/js"
		git init -q
		printf 'rattle/** -text\n' >.gitattributes
		cp -r "$work/other/rattle/slab" rattle/
		cp "$work/other/snek.toml" .
		cat >>snek.toml <<TOML

[external.slab_store]
git = "https://example.com/dependency"
rev = "$rev"
path = "rattle/slab_store"
TOML
		sha=$(sha256sum "$work/other/rattle/slab_store/snek.toml" | cut -d' ' -f1)
		root_sha=$(sha256sum "$work/dependency/snek.toml" | cut -d' ' -f1)
		sed -i.old "s|  rattle/slab_store/|  $rev:rattle/slab_store/|" rattle/slab/mir/sources.sha256
		rm rattle/slab/mir/sources.sha256.old
		awk -v sha="$sha" -v rev="$rev" '
			/rattle\/slab_store\/specs\/Allows[.]antt$/ { print sha "  " rev ":rattle/slab_store/snek.toml" }
			{ print }
		' rattle/slab/mir/sources.sha256 >rattle/slab/mir/sources.sha256.new
		mv rattle/slab/mir/sources.sha256.new rattle/slab/mir/sources.sha256
		printf '%s  %s:snek.toml\n' "$root_sha" "$rev" >>rattle/slab/mir/sources.sha256
		sources_sha=$(sha256sum rattle/slab/mir/sources.sha256 | cut -d' ' -f1)
		awk -v hash="$sources_sha" '{ if ($2 == "sources.sha256") print hash "  sources.sha256"; else print }' \
			rattle/slab/mir/rpkg.sha256 >rattle/slab/mir/rpkg.sha256.new
		mv rattle/slab/mir/rpkg.sha256.new rattle/slab/mir/rpkg.sha256
		run js slab --size --allow-stale-mir --out "$work/package"
		[ -s "$work/package/index.wasm" ] || fail "snek js wrote no external package"
		sed -i.old "/$rev:.*[.]rt$/s/^[^ ]*/bad/" rattle/slab/mir/sources.sha256
		if "$snek" js slab >"$work/log" 2>&1; then fail "snek js trusted an incorrect external hash"; fi
		says "the MIR that Git has of slab is of other sources"
	)
fi

# A new repository, in a folder that Git knows nothing of. Its crate is one of any host.
(
	mkdir "$work/new"
	cd "$work/new"
	run init demo --repository example/demo
	says 'snek prove --write demo'
	cd demo
	[ -d .git ] || fail "snek init made no repository of Git's"
	if "$snek" init --name other >"$work/log" 2>&1; then fail "snek init replaced a snek.toml"; fi
	says 'replaces nothing'
	run list
	[ "$(cat "$work/log")" = demo ] || fail "it lists another crate than demo"
	[ ! -e "$work/new/.git" ] || fail "snek init wrote outside its folder"
)

if ! "$snek" toolchain --can-prove; then
	# Each release has to prove on these.
	case $(uname -sm) in "Linux x86_64" | "Linux aarch64" | "Darwin arm64") fail "it can't prove on this host" ;; esac
	(cd "$work/new/demo" && run status demo)
	says 'rattle/demo mir: unknown'
	run status rattle/spike
	says 'rattle/spike mir: unknown'
	says 'and so has this host'
	for words in prove check; do
		if "$snek" "$words" spike >"$work/log" 2>&1; then fail "it can $words here"; fi
		says "can't run the pinned Rattle on this host"
	done
	echo "snek works in another repository, and proves nothing on this host"
	exit
fi

case ${SNEK_STANDALONE_PROVE:-1} in
0)
	echo "snek works in another repository, and SNEK_STANDALONE_PROVE=0 left out the proofs"
	exit
	;;
1) ;;
*) fail "SNEK_STANDALONE_PROVE is 0 or 1" ;;
esac

# shellcheck source=snek/tests/without-nix.sh
source "$ours/snek/tests/without-nix.sh"
# ARM64 uses LLVM once to install the runner. Subsequent setup and proofs work without it.
if [ "$(uname -m)" != x86_64 ]; then run toolchain; fi
unset MIR2LLVM_CLANG
mkdir "$work/no-llvm"
for it in clang opt llvm-link llc; do
	printf '#!/bin/sh\necho "a proof ran %s" >&2\nexit 1\n' "$it" >"$work/no-llvm/$it"
done
chmod +x "$work/no-llvm"/*
PATH=$work/no-llvm:$PATH
# Outside any repository the pins are those in this `snek`.
(
	mkdir "$work/empty"
	cd "$work/empty"
	run toolchain
	[ -z "$(ls -A)" ] || fail "snek toolchain wrote to the folder it ran in"
)
run toolchain
# What `snek init` says to run next, in that order.
(
	cd "$work/new/demo"
	run check demo
	says 'rattle/demo: trial passed, which proves nothing'
	run prove --write demo
	says 'rattle/demo: proven'
	grep -qF '{"call":"double","args":[4294967295],"result":"8589934590"}' rattle/demo/mir/calls.txt || fail "the interpreter recorded no call of demo"
	run rs emit demo
	grep -q 'pub fn double' .tmp/generated/demo/api.rs || fail "the Rust of demo has no double"
	run ffi demo --lang python
	run prove --check demo
)
# A new crate may bootstrap local MIR, but ordinary writes and uploads always need cases.
if "$snek" record spike >"$work/log" 2>&1; then fail "record ran without its chooser"; fi
says 'record/choose.py'
mv rattle/spike/mir "$work/spike-mir"
mkdir rattle/spike/mir
: >rattle/spike/mir/cases.txt
if "$snek" prove --write --upload spike >"$work/log" 2>&1; then fail "uploaded without cases"; fi
says 'has no input of spike::sum'
if "$snek" prove --write --bootstrap-cases --upload spike >"$work/log" 2>&1; then fail "uploaded during bootstrap"; fi
says 'cannot be used with'
run prove --write --bootstrap-cases spike
test -s rattle/spike/mir/rpkg.sha256 || fail "bootstrap wrote no hash"
# Its hashes agree, but it isn't done without cases.
run list --stale
grep -qx spike "$work/log" || fail "a program without cases is fresh"
if "$snek" prove --write --stale >"$work/log" 2>&1; then fail "wrote without cases"; fi
says 'has no input of spike::sum'
echo 'sum 00' >rattle/spike/mir/cases.txt
if "$snek" prove --write spike >"$work/log" 2>&1; then fail "wrote without Miri cases"; fi
says 'has no Miri case of spike::sum'
rm -r rattle/spike/mir
mv "$work/spike-mir" rattle/spike/mir
run prove --check slab_c
says 'rattle/slab_c: proven'
says 'MIR only, no interpreter runs. These generated ABI entry points require a foreign caller.'
# Folders each bring what they use, also what only this `snek` has.
run prove rattle/slab_c rattle/slab
says 'rattle/slab_c: proven'
says 'rattle/slab: proven'
# A conflict in what is beside the MIR of slab is no answer about slab_c either, which is proved after it in the same run.
rm -r rattle/{slab_node,slab_node_raw,slab_py,slab_pyraw}
rm -r "$work/rattle" && cp -r rattle "$work/rattle"
sed 's/^[0-9a-f]/x/' rattle/slab/mir/rpkg.sha256 >"$work/theirs"
git merge-file -q rattle/slab/mir/rpkg.sha256 /dev/null "$work/theirs" && fail "no conflict"
printf '%s\n' slab slab_c | lists
run prove --write --stale
says 'so they are proved: slab slab_c'
says 'wrote rattle/slab/mir/rpkg.sha256'
says 'rattle/slab_c: proven'
diff -r rattle "$work/rattle" >&2 || fail "it wrote other files over a conflict"
lists </dev/null
# What C has to keep is named wherever the crates are, by a run and by a look.
mkdir -p "$work/placed/proofs/rt"
cp -r "$ours"/rattle/{c_abi,c_abi_raw,c_abi_models} "$work/placed/proofs/rt"
cd "$work/placed"
for file in proofs/rt/c_abi*/snek.toml; do
	sed -i.old '/^# What it is a port of/,$d' "$file"
	rm "$file.old"
done
git init -q
printf 'repository = "kixel-ai/snek"\nmir-url = "https://mir.moq.dev"\ncrates = ["proofs/rt/*"]\n' >snek.toml
printf 'proofs/rt/** -text\n' >.gitattributes
run prove --write c_abi_models
says 'proofs/rt/c_abi_models: conditional'
says 'c_abi_raw::is_odd'
run status c_abi_models --target mir
says 'proofs/rt/c_abi_models mir: conditional'
says 'c_abi_raw::is_odd'
# A whole check sees this crates-dir. A link outside a proof only rules out taking a pass.
unset SNEK_NO_CACHE
run prove --check
run prove --check
says 'nothing changed since this host checked all of this'
ln -s ../../../snek.toml proofs/rt/c_abi_models/LICENSE
run prove --check
if grep -qF 'nothing changed since' "$work/log"; then fail "a link took a pass"; fi
ln -s main.rt proofs/rt/c_abi_models/src/link.rt
if "$snek" prove --check >"$work/log" 2>&1; then fail "a link in a source was taken"; fi
says 'link.rt is no file or folder'
cd "$work/other"
rm -r rattle/{slab,slab_store,slab_c,spike}
mkdir -p rattle/doubled/{src,proofs}
echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >rattle/doubled/proofs/Lib.antt
cat >rattle/doubled/snek.toml <<'TOML'
deps = ["record"]
[rs]
exports = ["doubled::double"]
calls = "doubled::recorded"
TOML
cat >rattle/doubled/src/calls.rt <<'RATTLE'
use crate::double;
use record::{Log, call};

struct Here;

pub fn script() -> String {
    let mut log: Log<Here> = Log::empty();
    call!(log, double(21));
    log.into_text()
}
RATTLE
cat >rattle/doubled/src/main.rt <<'RATTLE'
//! A crate of another repository, which uses `record`.

mod calls;

#[total]
pub fn double(x: u32) -> u64
    ensures { result ≡ 2 * x }
{
    x as u64 * 2
}

#[unconfined]
fn recorded() {
    record::print(&calls::script());
}

#[unconfined]
fn main() -> u8 {
    recorded();
    if double(3) == 6 { 0 } else { 1 }
}
RATTLE
cp rattle/doubled/snek.toml "$work/doubled.toml"
sed -i '/^calls =/d' rattle/doubled/snek.toml
if "$snek" prove --write doubled >"$work/log" 2>&1; then fail "wrote without covering double"; fi
says 'exports doubled::double without calls'
mv "$work/doubled.toml" rattle/doubled/snek.toml
run prove --write doubled
cp .tmp/proofs/doubled.mir "$work/written.mir"
says 'rattle/doubled: proven'
grep -qF '{"call":"double","args":[21],"result":"42"}' rattle/doubled/mir/calls.txt || fail "the interpreter recorded no call"
grep -q '  rattle/record/src/lib.rt$' rattle/doubled/mir/sources.sha256 || fail "the sources lack those of snek"
# Adding a license and a Rust fixture must leave both the ledger and every proof step reusable.
mkdir -p rattle/doubled/src/fuzz/captures
echo license >rattle/doubled/LICENSE-MIT
printf '\377\000' >rattle/doubled/src/fuzz/captures/frame.bin
# Hosted and native builds have different helper steps. Count this host's fully cached plan.
"$snek" prove --check --json doubled >"$work/log" || fail "checking the unchanged proof"
steps=$(jq -e 'select(.ok and .ran == []) | .reused' "$work/log") || fail "the unchanged proof did not reuse every step"
[ ! -e .tmp/proofs/doubled.mir ] || fail "--check left a MIR copy"
run prove --check --out "$work/checked" doubled
cmp "$work/written.mir" "$work/checked/doubled.mir" || fail "--check --out exported different MIR"
run rs emit doubled --out "$work/rust"
grep -q 'pub fn double' "$work/rust/api.rs" || fail "the Rust has no double"
[ "$(git ls-files -co --exclude-standard | grep -cv '^rattle/doubled/')" = 3 ] || fail "it wrote more than the crate's own files"

# Edit the executable behind the wrapper too. A missing marker must fail the test.
run rs translator-digest
binary=$(sed -n 2p "$work/log")
planted() {
	python3 -I - "$binary" "$1" "$2" <<'PYTHON'
import os, re, secrets, sys
program, out, marker = sys.argv[1:]
old = open(program, "rb").read()
if marker == "unrelated":
    # Change only a diagnostic from cmd/explain.rs, including in a signed Mach-O.
    pattern = b"only crates of this checkout have records"
    replacement = b"only crates of that checkout have records"
else:
    pattern = re.escape(marker.encode()) + b"[0-9a-f]{64}"
    replacement = marker.encode() + secrets.token_hex(32).encode()
new, count = re.subn(pattern, replacement, old)
if not count:
    sys.exit(f"missing {marker} in {program}")
with open(out, "wb") as file:
    file.write(new)
os.chmod(out, 0o755)
PYTHON
	# macOS kills an unsigned or signature-invalid Mach-O before it can check the planted marker.
	if [ "$(uname -s)" = Darwin ]; then
		codesign --force --sign - "$1" >/dev/null 2>&1
	fi
}
run status doubled --target mir
says 'rattle/doubled mir: proven'
# Every step runs in it, so none is proven any more.
planted "$work/step" 'SNEK_SANDBOX_DIGEST='
if "$work/step" status doubled --target mir >"$work/log" 2>&1; then fail "a runner for another sandbox"; fi
says 'snek toolchain'
# That needs no runner of its own, which would be proven again for each new sandbox.
"$work/step" status --unsafe-rust-runner doubled --target mir >"$work/log" 2>&1 || fail "a status with another sandbox"
says 'rattle/doubled mir: stale'
planted "$work/unrelated" unrelated
"$work/unrelated" prove --check --json doubled >"$work/log" || fail "a proof after an unrelated CLI edit"
jq -e --argjson steps "$steps" '.ok and .ran == [] and .reused == $steps' "$work/log" >/dev/null || fail "an unrelated edit reran a step"

# Changing the worker invalidates every helper, but leaves the direct proof standing.
planted "$work/worker" 'SNEK_WORKER_DIGEST='
"$work/worker" status doubled --target mir >"$work/log" 2>&1 || fail "a status with another worker"
says 'rattle/doubled mir: proven'
"$work/worker" prove --check --json doubled >"$work/log" || fail "a proof with another worker"
jq -e --argjson steps "$steps" '
	(.ran | sort | unique) == ["doubled.expand", "doubled.print", "doubled.recorded.answers", "interpret.build", "mirtext.build", "record.expand"]
	and (.ran | length) >= 6
	and .reused > 0 and .reused + (.ran | length) == $steps
' "$work/log" >/dev/null || fail "the changed worker steps did not rerun while proof steps were reused"
# The command digests invalidate only the named operation when its output is unchanged.
planted "$work/print" 'SNEK_PRINT_DIGEST='
"$work/print" toolchain >"$work/log" 2>&1 || fail "setup with another printer"
"$work/print" status doubled --target mir >"$work/log" 2>&1 || fail "a status with another printer"
says 'rattle/doubled mir: proven'
"$work/print" prove --write --json doubled 2>/dev/null >"$work/log" || fail "a proof with another printer"
jq -e --argjson steps "$steps" '.ok and .ran == ["doubled.print"] and .reused + 1 == $steps' "$work/log" >/dev/null || fail "another printer did not rerun just print"
jq -e '(.wrote | sort) == ["rattle/doubled/mir/rpkg.sha256", "rattle/doubled/mir/sources.sha256"]' "$work/log" >/dev/null || fail "the sources are the same with another printer"

# The sources have the interpreter's too, as it gives `calls.txt`. Without that, it runs nothing, and an edit of it stales nothing.
planted "$work/interpret" 'SNEK_INTERPRET_DIGEST='
grep -q '  SNEK_INTERPRET_DIGEST$' rattle/doubled/mir/sources.sha256 || fail "the sources lack the interpreter that ran"
"$work/interpret" toolchain >"$work/log" 2>&1 || fail "setup with another interpreter"
"$work/interpret" prove --write --json doubled 2>/dev/null >"$work/log" || fail "a proof with another interpreter"
jq -e --argjson steps "$steps" '.ok and .ran == ["doubled.recorded.answers"] and .reused + 1 == $steps' "$work/log" >/dev/null || fail "another interpreter did not rerun just answers"
jq -e '(.wrote | sort) == ["rattle/doubled/mir/rpkg.sha256", "rattle/doubled/mir/sources.sha256"]' "$work/log" >/dev/null || fail "the sources are the same with another interpreter"
sed -i.old 's/^calls = .*/no-interp-reason = "This checks a crate that the interpreter never runs."/' rattle/doubled/snek.toml
rm rattle/doubled/snek.toml.old
run prove --write doubled
if grep -q 'SNEK_INTERPRET_DIGEST\|  rattle/interpret/' rattle/doubled/mir/sources.sha256; then fail "the sources have an interpreter that runs nothing"; fi
"$work/interpret" prove --write --json doubled 2>/dev/null >"$work/log" || fail "a proof without the interpreter"
jq -e '.wrote == []' "$work/log" >/dev/null || fail "another interpreter changed a crate that it never runs"

echo "snek proves a crate in another repository, and what is bundled in it is in the keys"
