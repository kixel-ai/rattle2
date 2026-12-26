#!/usr/bin/env bash
# standalone.sh SNEK
#
# Tests this executable of `snek` in a repository that has none of our scripts, just a snek.toml and crates. On any host it gets
# the MIR of `spike` and translates that. On x86-64 Linux it also proves a crate there, and checks that an edit of what is
# bundled reaches the keys of the proof. Elsewhere it checks that `snek` refuses to prove.
set -euo pipefail

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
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
cp -r rattle/{slab,slab_store,slab_c,slab_py,slab_pyraw,spike} "$work/other/rattle"
cd "$work/other"
# This repository pins no original, and what a crate ports isn't in its MIR.
for crate in slab slab_store; do
	sed -i.old '/^# What it is a port of/,$d' "rattle/$crate/snek.toml" && rm "rattle/$crate/snek.toml.old"
done
git init -q
echo .tmp/ >.gitignore
printf 'repository = "kixel-ai/rattle2"\nmir_url = "https://mir.moq.dev"\n' >snek.toml

# Its sources are those that our MIR is of only if this `snek` prints as ours does.
run fetch spike
run rs emit spike --out "$work/rust"
grep -q 'pub fn sum_of' "$work/rust/api.rs" || fail "the Rust has no sum_of"
# What a package's build.rs compares, which needs no repository.
(cd "$work" && run rs translator-digest)
[ "$(head -n 1 "$work/log" | grep -cE '^[0-9a-f]{64}$')" = 1 ] || fail "it has no hash of its translator"
# It names the program behind a wrapper such as Nix's, which has to say the same.
"$(sed -n 2p "$work/log")" rs translator-digest | diff - "$work/log" >&2 || fail "it names another snek"
# The functions for C and CPython are as we have them, over the runtime in this `snek`, so our proof is of these sources too.
run fetch slab slab_c slab_py
run ffi slab --lang c,python --out "$work/ffi"
# has PROGRAM CRATE...: whether its sources have these, which only this `snek` has.
has() {
	local program=$1 it
	shift
	for it in "$@"; do
		[ ! -e "rattle/$it" ] || fail "it wrote $it here"
		grep -q "  rattle/$it/src/lib.rt\$" "rattle/$program/mir/sources.sha256" || fail "the sources of $program lack $it"
	done
}
for it in slab_c slab_py slab_pyraw; do
	diff -r --exclude=mir --exclude=imports.axioms "$work/ffi/rattle/$it" "rattle/$it" >"$work/log" || fail "it writes another $it than ours"
done
has slab_c ffi_free ffi_parked ffi_runtime history
has slab_py cpython cpython_glue cpython_raw cpython_values ffi_free ffi_runtime history
if "$snek" drift >"$work/log" 2>&1; then fail "a repository without ports has a drift"; fi
says 'none of these ports any file'

if [ "$(uname -sm)" != "Linux x86_64" ]; then
	run status rattle/spike
	says 'rattle/spike mir: unknown'
	says 'and so has this host'
	for words in prove check; do
		if "$snek" "$words" spike >"$work/log" 2>&1; then fail "it can $words here"; fi
		says 'Rattle runs only on x86-64 Linux, so nothing can be proven here'
	done
	echo "snek works in another repository, and proves nothing on this host"
	exit
fi
if ! command -v nix >/dev/null && [ -z "${SNEK_RATTLE_ROOT:-}" ]; then
	echo "snek works in another repository, and nothing was proven, as this host has no Nix"
	exit
fi

run toolchain
run prove --check slab_c
says 'rattle/slab_c: proven'
# Folders each bring what they use, also what only this `snek` has.
run prove rattle/slab_c rattle/slab
says 'rattle/slab_c: proven'
says 'rattle/slab: proven'
# What C has to keep is named wherever the crates are, by a run and by a look.
mkdir -p "$work/placed/proofs/rt"
cp -r "$ours"/rattle/{c_abi,c_abi_raw,c_abi_models} "$work/placed/proofs/rt"
cd "$work/placed"
sed -i '/^# What it is a port of/,$d' proofs/rt/c_abi*/snek.toml
git init -q
printf 'repository = "kixel-ai/rattle2"\nmir_url = "https://mir.moq.dev"\ncrates_dir = "proofs/rt"\n' >snek.toml
run prove --write c_abi_models
says 'proofs/rt/c_abi_models: conditional'
says 'c_abi_raw::is_odd'
run status c_abi_models --target mir
says 'proofs/rt/c_abi_models mir: conditional'
says 'c_abi_raw::is_odd'
# A whole check sees this crates_dir. A link outside a proof only rules out taking a pass.
unset RATTLE2_NO_CACHE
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
rm -r rattle/{slab,slab_store,slab_c,slab_py,slab_pyraw,spike}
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
run prove --write doubled
says 'rattle/doubled: proven'
grep -qF '{"call":"double","args":[21],"result":"42"}' rattle/doubled/mir/calls.txt || fail "the interpreter recorded no call"
grep -q '  rattle/record/src/lib.rt$' rattle/doubled/mir/sources.sha256 || fail "the sources lack those of snek"
run prove --check doubled
says '0 steps ran'
run rs emit doubled --out "$work/rust"
grep -q 'pub fn double' "$work/rust/api.rs" || fail "the Rust has no double"
[ "$(git ls-files -co --exclude-standard | grep -cv '^rattle/doubled/')" = 2 ] || fail "it wrote more than the crate's own files"

# A program that only starts this one has no scripts in it.
if [ "$(head -c 4 "$snek" | tail -c 3)" != ELF ] || ! grep -qF '# Runs the command, and prints how it ended' "$snek"; then
	echo "snek proves a crate in another repository. It is a wrapper, so what is bundled in it wasn't edited"
	exit
fi
# planted OUT TEXT: this executable with another comment in a script that is bundled, which no run has seen before.
planted() {
	python3 -I - "$snek" "$1" "$2" <<'PYTHON'
import os, random, string, sys
program, out, text = sys.argv[1:]
old = open(program, "rb").read()
text = text.encode()
assert old.count(text) >= 1, "the script isn't in it"
other = b"# " + "".join(random.choices(string.ascii_lowercase, k=len(text) - 2)).encode()
with open(out, "wb") as file:
    file.write(old.replace(text, other))
os.chmod(out, 0o755)
PYTHON
}
run status doubled --target mir
says 'rattle/doubled mir: proven'
# Every step runs in it, so none is proven any more.
planted "$work/step" '# Runs the command, and prints how it ended'
if [ -z "${SNEK_RUNNER:-}" ]; then
	if "$work/step" status doubled --target mir >"$work/log" 2>&1; then fail "a runner for another sandbox"; fi
	says 'snek toolchain'
	"$work/step" toolchain >"$work/log" 2>&1 || fail "setup for another sandbox"
fi
"$work/step" status doubled --target mir >"$work/log" 2>&1 || fail "a status with another step.sh"
says 'rattle/doubled mir: stale'
# Only what prints sees this one, and the proof stays.
planted "$work/print" '# Runs in the sandbox. The folders are in rattle/'
"$work/print" status doubled --target mir >"$work/log" 2>&1 || fail "a status with another print.sh"
says 'rattle/doubled mir: proven'
"$work/print" prove --write --json doubled 2>/dev/null >"$work/log" || fail "a proof with another print.sh"
[ "$(jq -c .ran "$work/log")" = '["doubled.print"]' ] || fail "another print.sh ran other steps than that"
jq -e '(.wrote | sort) == ["rattle/doubled/mir/rpkg.sha256", "rattle/doubled/mir/sources.sha256"]' "$work/log" >/dev/null || fail "the sources are the same with another print.sh"

echo "snek proves a crate in another repository, and what is bundled in it is in the keys"
