#!/usr/bin/env bash
# Tests when `snek` reads all of Rattle's standard library, and when it goes by the stamps of its files, on two small crates in a
# checkout and a cache of their own. A damaged library must leave nothing that a proof takes. It needs the toolchain.
set -euo pipefail
unset SNEK_NO_CACHE SNEK_SEED_CACHE

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [ -z "${SNEK_BIN:-}" ]; then
	cargo build -q -p snek
	SNEK_BIN=${CARGO_TARGET_DIR:-target}/debug/snek
fi
# A build beside this one can replace that file.
snek=$work/snek
cp "$SNEK_BIN" "$snek"
export SNEK_BIN=$snek

fail() {
	cat "$work/log" >&2 || true
	echo "FAIL: $*" >&2
	exit 1
}
says() { grep -qF -- "$1" "$work/log" || fail "it doesn't say: $1"; }
silent() { if grep -qF -- "$1" "$work/log"; then fail "it says: $1"; fi; }

# Rattle's own cache stays as it is. The new one has a copy of the library to damage, and of others' runs only the runner.
eval "$("$snek" pins)"
real=${XDG_CACHE_HOME:-$HOME/.cache}/snek
library=$work/cache/snek/rattle/$RATTLE_COMMIT/${STDLIB##*/}
mkdir -p "${library%/*}" "$work/one/rattle/corpus"
for shared in roots "$RATTLE_COMMIT/src"; do ln -s "$real/rattle/$shared" "$work/cache/snek/rattle/$shared"; done
cp -a --reflink=auto "$STDLIB" "$library"
chmod -R u+w "$library"
if [ "$(uname -m)" = x86_64 ]; then cp -r "$real/runners" "$work/cache/snek/"; fi
cp snek.toml "$work/one"
export XDG_CACHE_HOME=$work/cache CARGO_MANIFEST_DIR=$work/one
cd "$work/one"
for crate in low top; do
	mkdir -p "rattle/$crate"/{src,proofs}
	echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"rattle/$crate/proofs/Lib.antt"
done
touch rattle/low/snek.toml
printf '%s\n' 'deps = ["low"]' '[rs]' 'exports = ["top::main"]' 'no-interp-reason = "The program only runs its main."' 'shown = ["top::main"]' >rattle/top/snek.toml
cat >rattle/low/src/lib.rt <<'RATTLE'
#[total]
pub fn double(x: u32) -> u64
    ensures { result ≡ 2 * x }
{
    x as u64 * 2
}
RATTLE
cat >rattle/top/src/main.rt <<'RATTLE'
use low::double;

fn main() -> u8
    ensures { result ≡ 0 }
{
    (double(3) - 6) as u8
}
RATTLE
printf 'rattle/** -text\n' >.gitattributes
git init -q .
git add .

damaged=$(find "$library/crates" -name '*.theorem' | sort | head -n 1)
flip() {
	python3 -c 'import sys
with open(sys.argv[1], "r+b") as f:
    byte = f.read(1)[0]
    f.seek(0)
    f.write(bytes([byte ^ 1]))' "$damaged"
}
# No program can set a `ctime`, so this gives the file's record the stamp that it has now, as if a disk had lost a bit of it.
unseen() {
	python3 -c 'import hashlib, os, struct, sys
header, seen, it = b"snek seen 1\n", sys.argv[1], os.stat(sys.argv[2])
now = struct.pack("<6q", it.st_dev, it.st_ino, it.st_size, it.st_mtime_ns, it.st_ctime_ns, it.st_mode)
data = open(seen, "rb").read()[len(header) + 32:]
records = [data[at:at + 112] for at in range(0, len(data), 112)]
new = [one[:64] + now if one[72:80] == now[8:16] else one for one in records]
assert new != records
data = b"".join(new)
open(seen, "wb").write(header + hashlib.sha256(data).digest() + data)' .tmp/snek/seen "$damaged"
}
receipts() { find "$XDG_CACHE_HOME/snek/steps" -type f | sort; }
prove() { "$snek" prove "$@" rattle/top >"$work/log" 2>&1; }
trial() { "$snek" check rattle/top >"$work/log" 2>&1; }
prove --write || fail "a proof before the library changes"
trial || fail "a trial before the library changes"

flip
for command in 'check rattle/top' 'prove rattle/top' 'prove --write rattle/top' 'cache verify'; do
	# shellcheck disable=SC2086 # Each is a few words.
	if "$snek" $command >"$work/log" 2>&1; then fail "$command with a changed library"; fi
	says 'differs from the pinned library'
done
unseen
# These can only pass if they don't read it.
trial || fail "a trial read the whole library"
says '1 step ran'
prove || fail "a proof that runs nothing read the whole library"
says '0 steps ran'
for command in 'prove --write rattle/top' 'prove --no-cache rattle/top' upload 'cache verify' toolchain; do
	# shellcheck disable=SC2086
	if "$snek" $command >"$work/log" 2>&1; then fail "$command went by a stamp"; fi
	says 'differs from the pinned library'
done
# The trial of the program needs the new contracts of its library. A proof would take what this left of them.
sed -i 's/result ≡ 2 \* x/result ≡ x * 2/' rattle/low/src/lib.rt
refused() {
	receipts >"$work/receipts"
	for command in check prove; do
		if "$snek" "$command" rattle/top >"$work/log" 2>&1; then fail "$command ran a step for others with a damaged library"; fi
		says 'differs from the pinned library'
		silent 'passed '
		receipts | diff "$work/receipts" - >&2 || fail "$command left a receipt of a damaged library"
	done
}
refused
flip
prove --write || fail "with the library repaired"
says 'low.contracts'
trial || fail "a trial with the library repaired"

# The same with just the contracts gone, as an edit has its interface run first.
receipts | xargs grep -lF '"step":"low.contracts"' >"$work/contracts" || fail "no receipt of the contracts"
xargs rm <"$work/contracts"
flip
unseen
refused
flip
prove || fail "with the library repaired again"
says 'low.contracts'
silent 'low.interface'
