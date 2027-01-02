#!/usr/bin/env bash
# Tests `snek` with the pinned Rattle, on small crates in a checkout and a cache of their own: what holds is proven, once for
# all checkouts, and what doesn't leaves nothing proven. It needs the toolchain.
set -euo pipefail
# `just ci --no-cache` sets it.
unset SNEK_NO_CACHE SNEK_SEED_CACHE

cd "$(dirname "$0")/.."
# Elsewhere `mir2llvm` makes the executables, with the LLVM of its shell.
if [ "$(uname -m)" != x86_64 ] && [ -z "${MIR2LLVM_CLANG:-}" ]; then exec nix develop .#llvm --command rattle/test.sh; fi
here=$PWD
work=$(mktemp -d)
# Nobody can write to a checkout in the cache, so `rm` alone can't empty one.
trap '[ ! -d "$work/cache/snek/git" ] || chmod -R u+w "$work/cache/snek/git"; rm -rf "$work"' EXIT
cargo build -q -p snek
# A build beside this one can replace that file, and `snek` takes no pass of another one.
snek=$work/snek
cp "${CARGO_TARGET_DIR:-target}/debug/snek" "$snek"
export SNEK_BIN=$snek

fail() {
	echo "FAIL: $*" >&2
	cat "$work/log" >&2 || true
	# The log is long, and of an output that was cut only the end is left.
	echo "FAIL: $*" >&2
	exit 1
}

# A copy of the standard library in this folder, as nothing takes one through a link.
library() {
	cp -a --reflink=auto "$STDLIB" "$1/"
	chmod -R u+w "$1/${STDLIB##*/}"
}

# Rattle's own cache stays the same, and `snek` gets a new one, with the pinned library and no other that this host has.
mkdir -p "$work/cache/snek" "$work/one/rattle/corpus"
eval "$("$snek" pins)"
mkdir -p "$work/cache/snek/rattle/$RATTLE_COMMIT"
mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}/snek/rattle/roots"
for shared in roots "$RATTLE_COMMIT/src"; do ln -s "${XDG_CACHE_HOME:-$HOME/.cache}/snek/rattle/$shared" "$work/cache/snek/rattle/$shared"; done
library "$work/cache/snek/rattle/$RATTLE_COMMIT"
# Keep the toolchain's runner but none of the receipts of other runs.
cp -r "${XDG_CACHE_HOME:-$HOME/.cache}/snek/runners" "$work/cache/snek/"
export XDG_CACHE_HOME=$work/cache CARGO_MANIFEST_DIR=$work/one
cp snek.toml "$work/one"
# Its object store is a folder served by a curl stub.
mkdir "$work/store"
cp snek/src/mir/curl.sh "$work/store/curl"
chmod +x "$work/store/curl"
export SNEK_R2_ENDPOINT=https://r2.test SNEK_R2_BUCKET=bucket SNEK_R2_ACCESS_KEY_ID=testid SNEK_R2_SECRET_ACCESS_KEY=testsecret
PATH=$work/store:$PATH
cd "$work/one"
for crate in test_double test_program test_shipped; do
	mkdir -p "rattle/$crate"/{src,proofs}
	echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"rattle/$crate/proofs/Lib.antt"
done
touch rattle/test_double/snek.toml
printf '%s\n' 'deps = ["test_double"]' '[rs]' 'exports = ["test_program::bytes_len", "test_program::read_once"]' 'interpreted = ["test_program::bytes_len", "test_program::read_once"]' >rattle/test_program/snek.toml
printf '%s\n' 'deps = ["test_double"]' '[rs]' 'package = "shipped"' 'exports = ["test_shipped::main"]' 'no-interp-reason = "The program only runs its main."' 'shown = ["test_shipped::main"]' >rattle/test_shipped/snek.toml
cat >rattle/test_double/src/lib.rt <<'RATTLE'
#[total]
pub fn double(x: u32) -> u64
    ensures { result ≡ 2 * x }
{
    x as u64 * 2
}
RATTLE
cat >>rattle/test_double/src/lib.rt <<'RATTLE'

pub fn bytes_len(input: &[u8]) -> u64 {
    input.len() as u64
}
RATTLE
cat >rattle/test_program/src/main.rt <<'RATTLE'
use test_double::double;

fn main() -> u8
    ensures { result ≡ 6 }
{
    double(3) as u8
}

pub fn bytes_len(input: &[u8]) -> u64 {
    input.len() as u64
}

#[unconfined]
pub fn read_once(_input: &[u8]) -> u64 {
    let mut byte = [0; 1];
    if std::io::Read::read(&mut std::io::stdin(), &mut byte).is_err() { 1 } else { 0 }
}
RATTLE
# One that we would translate, to a package of another name, and which has to end well.
cat >rattle/test_shipped/src/main.rt <<'RATTLE'
use test_double::double;

fn main() -> u8
    ensures { result ≡ 0 }
{
    (double(3) - 6) as u8
}
RATTLE
mkdir -p rattle/test_program/mir
printf '%s\n' 'bytes_len 00 miri' 'bytes_len 0102' 'read_once 00 miri' >rattle/test_program/mir/cases.txt
double=rattle/test_double/src/lib.rt program=rattle/test_program/src/main.rt
mir=.tmp/proofs/test_program.mir

git init -q .
printf 'rattle/** -text\n' >.gitattributes
git add .

prove() { "$snek" prove "$@" rattle/test_program >"$work/log" 2>&1; }
says() { grep -qF -- "$1" "$work/log" || fail "it doesn't say: $1"; }
silent() { if grep -qF -- "$1" "$work/log"; then fail "it says: $1"; fi; }
status() { "$snek" "${@:-status}" >"$work/log" 2>&1 || fail "$* failed"; }
none_proven() {
	[ ! -e "$mir" ] || fail "the MIR of an older verdict is still there"
	status status
	grep -E '^rattle/test_program mir: ' "$work/log" | grep -qv ': proven' || fail "it is proven"
}
runs() {
	local status=0
	"$here/rattle/sandbox.sh" --offline --proofs-in "$PWD/.tmp/proofs" "/proofs/$1" >"$work/log" 2>&1 || status=$?
	[ "$status" = 6 ] || fail "$1 exits with $status"
}

# The sandbox asks Nix for its root once, also when many start together, and again when the root is gone.
pins=$("$snek" pins)
eval "$pins"
new=$work/new/snek/rattle/$RATTLE_COMMIT
mkdir -p "$new" "$work/bin"
ln -s "$RATTLE_CACHE/src" "$new/src"
printf '#!/usr/bin/env bash\necho nix >>"%s"\nexec "%s" "$@"\n' "$work/nix.log" "$(command -v nix)" >"$work/bin/nix"
chmod +x "$work/bin/nix"
# The root's loader path differs between the two supported Linux hosts.
case "$(uname -m)" in
x86_64)
	loader=ld-linux-x86-64.so.2
	libdir=lib64
	;;
aarch64)
	loader=ld-linux-aarch64.so.1
	libdir=lib
	;;
*) fail "unsupported architecture $(uname -m)" ;;
esac
sandboxes() {
	local job jobs=()
	for _ in {1..8}; do
		# They have the loader's cache, and none can write to it.
		# shellcheck disable=SC2016 # The inner Bash expands them.
		PATH=$work/bin:$PATH XDG_CACHE_HOME=$work/new "$here/rattle/sandbox.sh" --offline bash -euc "
			cache=\$(dirname \"\$(dirname \"\$(realpath /$libdir/$loader)\")\")/etc/ld.so.cache
			ldconfig -p -C \"\$cache\" | grep \"libstdc++.so.6 .* => /usr/$libdir/\"
			if echo >>\"\$cache\"; then exit 1; fi
		" >>"$work/log" 2>&1 &
		jobs+=($!)
	done
	for job in "${jobs[@]}"; do wait "$job" || fail "a sandbox $1"; done
	[ "$(wc -l <"$work/nix.log")" = "$2" ] || fail "the sandboxes $1 asked Nix $(wc -l <"$work/nix.log") times in all, not $2"
}
sandboxes "without a root" 1
sandboxes "with a root" 1
ln -sfn "/nix/store/$(printf %032d 0)-gone" "$work"/new/snek/rattle/roots/rattle-root-*[0-9a-f]
sandboxes "whose root is gone" 2

# Only the scripts build the loader cache. A concurrent status never needs it.
ln -s "$work/cache/snek/runners" "$work/new/snek/runners"
library "$new"
roots=$work/new/snek/rattle/roots
cold() { XDG_CACHE_HOME=$work/new "$@" >>"$work/log" 2>&1; }
cold "$snek" status || fail "a status with a new cache"
for _ in {1..10}; do
	rm "$roots"/*.ld.so.cache
	jobs=()
	for _ in {1..4}; do
		cold "$here/rattle/sandbox.sh" --offline bash -c 'sleep 0.1 && ldconfig --version' &
		jobs+=($!)
		cold "$snek" status &
		jobs+=($!)
	done
	for job in "${jobs[@]}"; do wait "$job" || fail "a sandbox that starts with others without the loader's cache"; done
done
[ -z "$(find "$roots" -name '*.ld.so.cache.??????')" ] || fail "a loader's cache was left half made"

prove --executable || fail "a true contract across two crates"
says 'rattle/test_program: proven'
[ -s "$mir" ] || fail "no MIR"
runs test_program
cp "$mir" "$work/mir"

# `--write` plans the real print and interpreter steps. Their helper binaries are inputs to the
# sandbox, not public proof exports, so recover the freshly recorded object by its output path.
# The print step runs the program, which has to end well.
cp "$program" "$work/main.rt"
sed -i 's/result ≡ 6/result ≡ 0/; s/double(3) as u8/(double(3) - 6) as u8/' "$program"
prove --write || fail "write answers"
says 'rattle/test_program: proven'
helper() {
	local name=$1 entry digest packed
	for entry in "$work/cache/snek/steps"/*; do
		[ -f "$entry" ] || continue
		digest=$(sed '1d' "$entry" | jq -r --arg path "proofs/$name" '.outputs[$path] // empty')
		[ -n "$digest" ] || continue
		packed="$work/cache/snek/objects/$digest.zst"
		if [ -f "$work/cache/snek/unpacked/$digest" ]; then
			cp "$work/cache/snek/unpacked/$digest" "$work/$name"
		else
			zstd -q -d -c "$packed" >"$work/$name"
		fi
		chmod +x "$work/$name"
		return 0
	done
	fail "the cache has no $name helper"
}
helper mirtext
helper interpret

# Alter only the canonical kind, keeping a well-formed header and the original checksum.
"$work/mirtext" program "$mir" test_program::main | jq -e '.provenance.kind == "proved-mir"' >/dev/null
python3 - "$mir" "$work" <<'PYTHON'
from pathlib import Path
import sys
data = Path(sys.argv[1]).read_bytes()
header, payload = data.split(b"\n", 1)
assert header.endswith(b" proved-mir")
for kind in (b"unknown-mir", b"unproved-mir"):
    (Path(sys.argv[2]) / kind.decode()).write_bytes(header.removesuffix(b"proved-mir") + kind + b"\n" + payload)
(Path(sys.argv[2]) / "damaged").write_bytes(data[:-1] + bytes([data[-1] ^ 1]))
PYTHON
for kind in unknown-mir unproved-mir damaged; do
	if "$work/mirtext" program "$work/$kind" test_program::main >"$work/log" 2>&1; then fail "accepted $kind"; fi
	case $kind in
	unknown-mir) says 'unknown MIR kind unknown-mir' ;;
	unproved-mir) says 'attestation inconsistent with unproved-mir' ;;
	damaged) says 'damaged MIR payload' ;;
	esac
done

# The same image-free verdict as the hosted runner uses, also on native x86-64.
# Check the exact list inside the attestation against the compiler's sidecar.
(
	cd "$work"
	cat >foreign.rt <<'RATTLE'
unsafe extern "C" {
    #[link_name = "sample_byte"]
    safe fn sample() -> u8;
}
fn main() -> u8 { sample() }
RATTLE
	use_logic() {
		logic=(--crate-name probe --untracked --checked-logic "$STDLIB/checked_$1" --logic-hashes "$STDLIB/$1.hashes")
		while read -r name _; do logic+=(--logic "$name=$STDLIB/logic/$name/src"); done <"$STDLIB/$1.hashes"
	}
	use_logic logic
	core=$STDLIB/crates/core
	"$STDLIB/rattle" theorem "${logic[@]}" --interface "$core.rti" --contracts "$core.contracts" --output probe.theorem foreign.rt
	use_logic linux_logic
	verdict=("$STDLIB/rattle" verdict "${logic[@]}" --output probe.mir --mir "$core.theorem" probe.theorem)
	if "${verdict[@]}" --axiom probe::other >log 2>&1; then fail "accepted an unrelated foreign axiom"; fi
	says 'no `--axiom` allows'
	"${verdict[@]}" --axiom probe::sample
	grep -Fq 'axiom probe::sample, of the symbol `sample_byte`' probe.mir.axioms
	./mirtext program probe.mir probe::main | jq -e --rawfile list probe.mir.axioms \
		'.provenance == {kind: "conditional-mir", axioms: $list}' >/dev/null
)

# The standalone interpreter accepts both the old positional seed and the explicit option. Its
# reliable replay stays deterministic, while an IO fixture demonstrates that --unreliable really
# injects a short read or EINTR over a small seed range.
slice=$work/test_program.bytes_len.slice
"$work/mirtext" slice "$mir" test_program::bytes_len "$slice" >"$work/mirtext.log" 2>&1 || {
	cat "$work/mirtext.log" >&2
	fail "slice for interpret"
}
printf '00\n0102\n' >"$work/interpreter.cases"
for mode in positional named unreliable; do
	case $mode in
	positional) args=("$slice" test_program::bytes_len 1) ;;
	named) args=(--seed 1 "$slice" test_program::bytes_len) ;;
	unreliable) args=(--unreliable --seed 1 "$slice" test_program::bytes_len) ;;
	esac
	"$work/interpret" "${args[@]}" <"$work/interpreter.cases" >"$work/interpreter.$mode" 2>"$work/log" || fail "interpret $mode"
done

read_slice=$work/test_program.read_once.slice
"$work/mirtext" slice "$mir" test_program::read_once "$read_slice" >"$work/mirtext.log" 2>&1 || {
	cat "$work/mirtext.log" >&2
	fail "slice for unreliable interpret"
}
printf '00\n' >"$work/read.cases"
faulted=
for seed in {0..31}; do
	"$work/interpret" --seed "$seed" "$read_slice" test_program::read_once <"$work/read.cases" >"$work/read.reliable" 2>"$work/log" || fail "reliable read seed $seed"
	printf '0\n' >"$work/read.expected"
	diff -u "$work/read.expected" "$work/read.reliable" >"$work/log" || fail "reliable read seed $seed answers"
	"$work/interpret" --unreliable --seed "$seed" "$read_slice" test_program::read_once <"$work/read.cases" >"$work/read.unreliable" 2>"$work/log" || fail "unreliable read seed $seed"
	if grep -qx '1' "$work/read.unreliable"; then faulted=$seed; fi
done
[ -n "$faulted" ] || fail "unreliable mode injected no read fault over seeds 0..31"
printf '1\n2\n' >"$work/interpreter.expected"
for mode in positional named unreliable; do
	diff -u "$work/interpreter.expected" "$work/interpreter.$mode" >"$work/log" || fail "interpret $mode answers"
done

# The fixture manifest above only exists to make Snek build its real interpreter helper. Return to
# the ordinary proof-only fixture before the rest of this script exercises release and fetch flows.
echo 'deps = ["test_double"]' >rattle/test_program/snek.toml
cp "$work/main.rt" "$program"

# `--notes` deliberately reruns only diagnostic steps after a cached pass. The JSON output makes
# that coordination observable even when this small fixture has no optimizer declines to print.
if [ "$(uname -m)" = x86_64 ]; then
	"$snek" prove --o3 --notes --json rattle/test_program >"$work/notes.first" 2>"$work/log" || fail "first notes run"
	"$snek" prove --o3 --notes --json rattle/test_program >"$work/notes.second" 2>"$work/log" || fail "repeated notes run"
	jq -e '.ran | length > 0' "$work/notes.second" >/dev/null || fail "notes did not rerun a diagnostic step"
	for options in --no-fallback '--notes --no-fallback'; do
		# shellcheck disable=SC2086 # They are words.
		prove --o3 $options || fail "prove --o3 $options"
		says 'rattle/test_program: proven'
	done
fi

# Hosted ARM64 refuses the native-only diagnostics before it reads a crate.
if [ "$(uname -m)" = aarch64 ]; then
	for option in --notes --no-fallback; do
		if "$snek" prove --o3 "$option" rattle/test_program >"$work/log" 2>&1; then
			fail "hosted prove accepted $option"
		fi
		says "--notes and --no-fallback apply only to Rattle's x86-64 -O3 backend"
	done
fi

# The write-only pass removes executable exports, and `--o3` makes another one. Restore this output before the
# cache-hit check below, so that the check compares two identical executable plans.
prove --executable || fail "restore executable after write"
says 'rattle/test_program: proven'

# The same again writes neither the MIR, nor an executable, nor an unpacked object.
inodes() { find .tmp/proofs "$work/cache/snek/unpacked" -type f -printf '%p %i\n' | sort; }
inodes >"$work/inodes"
prove --executable || fail "the same again"
says '0 steps ran'
inodes | diff "$work/inodes" - >"$work/log" || fail "the same again wrote files"

# Changing the loader cache of the separate corpus sandbox has no effect on proof keys.
find "$work/new/snek" -mindepth 1 -maxdepth 1 ! -name rattle -exec rm -rf {} +
for entry in "$work/cache/snek"/*; do
	name=${entry##*/}
	if [ "$name" != rattle ]; then ln -s "$entry" "$work/new/snek/$name"; fi
done
cold_status() { XDG_CACHE_HOME=$work/new "$snek" status rattle/test_program --target mir >"$work/log" 2>&1 || true; }
cold_status
says 'rattle/test_program mir: proven'
chmod u+w "$roots"/*.ld.so.cache
echo >>"$(echo "$roots"/*.ld.so.cache)"
cold_status
says 'rattle/test_program mir: proven'

# Another checkout has the same cache.
cp -r . "$work/two"
rm -rf "$work/two/.tmp"
CARGO_MANIFEST_DIR=$work/two "$snek" prove "$work/two/rattle/test_program" >"$work/log" 2>&1 || fail "another checkout"
says '0 steps ran'
cmp "$work/mir" "$work/two/$mir" || fail "another checkout has other bytes"

# What other hosts need of a program is beside it, but for its MIR, which only the cache and the releases have.
"$snek" prove --write >"$work/log" 2>&1 || fail "--write"
says 'wrote rattle/test_shipped/mir/rpkg.sha256'
"$snek" prove --check >"$work/log" 2>&1 || fail "--check of what --write wrote"
silent 'DIFFERS'
if "$snek" upload --check >"$work/log" 2>&1; then fail "a release has what nobody uploaded"; fi
# shellcheck disable=SC2016 # They quote a command.
says '`snek upload shipped` uploads it'
"$snek" upload >"$work/log" 2>&1 || fail "an upload"
says 'uploaded the MIR of shipped'
"$snek" upload --check >"$work/log" 2>&1 || fail "a release lacks what was uploaded"
"$snek" lines shipped >"$work/log" 2>&1 || fail "the lines of a program"
says 'wrote rattle/test_shipped/lines.sha256'
if "$snek" upload --check >"$work/log" 2>&1; then fail "a release has lines that nobody uploaded"; fi
says 'has the lines of shipped'
"$snek" upload >"$work/log" 2>&1 || fail "an upload of lines"
says 'uploaded the lines of shipped'
"$snek" upload --check >"$work/log" 2>&1 || fail "a release lacks the lines that were uploaded"
"$snek" inspect mir test_shipped >"$work/program.mir"
grep -q '^fn test_shipped::main() -> u8 {$' "$work/program.mir" || fail "it is no MIR"

# A host that only fetched it has the same bytes, and nothing proven.
elsewhere() { XDG_CACHE_HOME=$work/elsewhere "$snek" "$@" >"$work/log" 2>&1; }
mkdir -p "$work/elsewhere/snek"
ln -s "$work/cache/snek/runners" "$work/elsewhere/snek/runners"
ln -s "$work/cache/snek/rattle" "$work/elsewhere/snek/rattle"
elsewhere fetch || fail "a fetch"
says 'fetched the MIR of shipped, which proves nothing here'
says 'fetched the lines of shipped, which proves nothing here'
elsewhere inspect mir test_shipped || fail "it isn't there"
cmp "$work/log" "$work/program.mir" || fail "it fetched other bytes"
cp -r . "$work/clone"
rm -rf "$work/clone/.tmp"
CARGO_MANIFEST_DIR=$work/clone elsewhere status || fail "a status after a fetch"
says 'rattle/test_shipped mir: unknown'
silent 'proven'

asset=$(echo "$work"/store/*.rpkg.zst)
cp "$asset" "$work/asset"
printf X | dd of="$asset" bs=1 seek="$(($(stat -c %s "$asset") / 2))" conv=notrunc status=none
rm -r "$work/elsewhere/snek"
if elsewhere fetch; then fail "a bundle with another byte was taken"; fi
says 'is damaged'
rm "$asset"
if elsewhere fetch; then fail "a fetch found what isn't there"; fi
says 'HTTP 404'
mv "$work/asset" "$asset"

# What a branch from before `snek.toml` brings.
mkdir -p generated/shipped
touch generated/shipped/mir2rs.toml
if elsewhere fetch; then fail "a fetch took a package with an old config"; fi
says 'delete generated/shipped/mir2rs.toml'
rm -r generated

# A hash that no proof gave, and an edit that nobody proved.
beside=rattle/test_shipped/mir
cp -r "$beside" "$work/beside"
sha256sum </dev/null | sed 's/-$/rpkg.json/' >"$beside/rpkg.sha256"
if "$snek" prove --check >"$work/log" 2>&1; then fail "--check passed a wrong hash"; fi
says 'DIFFERS rattle/test_shipped/mir/rpkg.sha256'
# shellcheck disable=SC2016 # They quote a command.
says '`snek prove --write shipped` writes'
if elsewhere fetch; then fail "a fetch found a wrong hash"; fi
rm -r "$beside" && cp -r "$work/beside" "$beside"
# Lines that nobody found, and those of another proof.
lines=rattle/test_shipped/lines.sha256
cp "$lines" "$work/lines"
sed -i '$s/^[0-9a-f]*/'"$(printf '0%.0s' {1..64})"'/' "$lines"
if "$snek" prove --check >"$work/log" 2>&1; then fail "--check passed the hash of no lines"; fi
says 'DIFFERS rattle/test_shipped/lines.sha256'
sed '1s/^[0-9a-f]*/'"$(printf '0%.0s' {1..64})"'/' "$work/lines" >"$lines"
if elsewhere fetch; then fail "a fetch took the lines of another proof"; fi
says 'is of another proof or other sources'
"$snek" prove --write >"$work/log" 2>&1 || fail "--write of lines"
says 'wrote rattle/test_shipped/lines.sha256'
cmp "$lines" "$work/lines" || fail "--write found other lines"
# A merge can leave what one proof wrote beside the package of another.
echo '// Another.' >>"$beside/shown.mir"
if "$snek" prove --check >"$work/log" 2>&1; then fail "--check passed the MIR of another proof"; fi
says 'DIFFERS rattle/test_shipped/mir/shown.mir'
if elsewhere fetch; then fail "a fetch took the MIR of another proof"; fi
says "aren't those that one proof wrote"
rm -r "$beside" && cp -r "$work/beside" "$beside"
# A package in the cache that isn't the one that Git has.
package=$work/cache/snek/mir/$(head -c 64 "$beside/rpkg.sha256").rpkg.zst
cp "$package" "$work/package"
for bytes in '{"schema_version":1}' ''; do
	printf %s "$bytes" >"$package"
	if "$snek" rs emit test_shipped --out "$work/emitted" >"$work/log" 2>&1; then fail "the package of no proof was translated"; fi
	says 'is damaged'
done
cp "$work/package" "$package"
# Nor is a function that isn't there exported.
cp rattle/test_shipped/snek.toml "$work/snek.toml"
sed -i 's/::main/::no_such/' rattle/test_shipped/snek.toml
if "$snek" prove --check >"$work/log" 2>&1; then fail "--check passed an export of nothing"; fi
says 'rattle/test_shipped/snek.toml names the functions that it prints and runs'
cp "$work/snek.toml" rattle/test_shipped/snek.toml
# The answers of a function that the interpreter doesn't run any more.
echo 00 >"$beside/old.txt"
if "$snek" prove --check >"$work/log" 2>&1; then fail "--check passed a file that no proof writes"; fi
says 'DIFFERS rattle/test_shipped/mir/old.txt'
if elsewhere fetch; then fail "a fetch took a file that no proof writes"; fi
says 'as a merge can leave them: old.txt.'
"$snek" prove --write >"$work/log" 2>&1 || fail "--write with an old file there"
says 'deleted rattle/test_shipped/mir/old.txt'
diff -r "$beside" "$work/beside" >&2 || fail "--write left another file"
sed -i '1i // An edit.' "$double"
if elsewhere fetch; then fail "a fetch took the MIR of other sources"; fi
says 'the MIR that Git has of shipped is of other sources than these'
if "$snek" upload >"$work/log" 2>&1; then fail "an upload of other sources"; fi
if "$snek" prove --check >"$work/log" 2>&1; then fail "--check passed other sources"; fi
says 'DIFFERS rattle/test_shipped/mir/sources.sha256'
diff -r "$beside" "$work/beside" >&2 || fail "--check wrote something"
# With --affected, the crate below brings the program, once, and --upload uploads its MIR.
if "$snek" prove --affected test_double >"$work/log" 2>&1; then fail "--affected without --write"; fi
sed -i 's/x as u64 \* 2/2 * x as u64/' "$double"
"$snek" prove --write --affected --upload test_double >"$work/log" 2>&1 || fail "--affected of a crate below"
says 'are proved too: shipped'
says 'wrote rattle/test_shipped/mir/sources.sha256'
says 'uploaded the MIR of shipped'
elsewhere fetch || fail "a fetch of what --affected wrote and uploaded"
"$snek" prove --write --affected rattle/test_double >"$work/log" 2>&1 || fail "--affected with nothing stale"
says '0 steps ran'
silent 'are proved too'
# Without a crate, both prove just what is stale, and a file that Git left in conflict is. That of a person stays so.
published() { (cd "$work/store" && sha256sum ./*.zst); }
conflicted() {
	sed 's/[0-9a-f]\{8\}/00000000/' "$1" >"$work/theirs"
	if git merge-file -q "$1" /dev/null "$work/theirs"; then fail "no conflict in $1"; fi
	grep -q '^=======$' "$1" || fail "no conflict in $1"
}
stale() {
	"$snek" list --stale >"$work/log" 2>&1 || fail "list --stale"
	diff <(printf '%s' "$1") "$work/log" >&2 || fail "it lists other stale programs"
}
fresh='is of these sources, so this proved nothing'
rm -rf "$work/fresh" && cp -r rattle "$work/fresh"
stale ''
published >"$work/published"
: >"$work/store/log"
for flag in --stale --affected; do
	"$snek" prove --write "$flag" --upload >"$work/log" 2>&1 || fail "$flag with nothing stale"
	says "$fresh"
	# shellcheck disable=SC2016 # They quote a command.
	says 'run `snek upload`, or `snek upload --check`'
	silent 'steps ran'
	"$snek" prove --write "$flag" --json >"$work/outcome" 2>"$work/log" || fail "$flag --json with nothing stale"
	jq -e '.ok and .ran == [] and .wrote == []' "$work/outcome" >/dev/null || fail "$flag --json gives no outcome"
done
[ ! -s "$work/store/log" ] || fail "a run with nothing stale asked the store"
# The programs are as they were, so the proofs are in the cache, and the store has the MIR, which it keeps.
for flag in --stale --affected; do
	for file in sources rpkg; do
		conflicted "$beside/$file.sha256"
		stale 'shipped
'
		"$snek" prove --write "$flag" --upload >"$work/log" 2>&1 || fail "$flag of a conflicted $file.sha256"
		says 'so they are proved: shipped'
		says '0 steps ran'
		says "wrote rattle/test_shipped/mir/$file.sha256"
		says 'the store has the MIR of all 1'
		silent 'rattle/test_program:'
		diff -r rattle "$work/fresh" >&2 || fail "$flag wrote other files over a conflicted $file.sha256"
	done
done
rm -r "$beside"
stale 'shipped
'
"$snek" prove --write --stale >"$work/log" 2>&1 || fail "--stale of a program without MIR"
diff -r rattle "$work/fresh" >&2 || fail "--stale wrote other files where there were none"
published | diff "$work/published" - >&2 || fail "--stale changed what the store has"
# Both sides of the inputs of an interpreted function are someone's, so then nothing is proved, nor written for the other program.
mkdir -p rattle/test_cases/{src,proofs,mir}
cp rattle/test_double/proofs/Lib.antt rattle/test_cases/proofs/
printf '%s\n' '[rs]' 'exports = ["test_cases::len"]' 'interpreted = ["test_cases::len"]' >rattle/test_cases/snek.toml
cat >rattle/test_cases/src/main.rt <<'RATTLE'
fn main() -> u8
    ensures { result ≡ 0 }
{
    0
}

pub fn len(input: &[u8]) -> u64 {
    input.len() as u64
}
RATTLE
cases=rattle/test_cases/mir/cases.txt
printf '%s\n' 'len 00 miri' 'len 01020304' >"$cases"
stale 'test_cases
'
"$snek" prove --write --stale >"$work/log" 2>&1 || fail "--stale of a new program"
says 'so they are proved: test_cases'
grep -qx 'len 01020304 4' "$cases" || fail "--stale wrote no answer"
stale ''
conflicted "$cases"
cp "$cases" "$work/cases"
rm "$beside/rpkg.sha256"
for flag in --stale --affected; do
	stale 'test_cases
shipped
'
	if "$snek" prove --write "$flag" --upload >"$work/log" 2>&1; then fail "$flag took a conflicted cases.txt"; fi
	says "$cases"
	# shellcheck disable=SC2016 # It quotes a format.
	says 'is no `FUNCTION INPUT ANSWER`'
	cmp "$cases" "$work/cases" || fail "$flag changed a conflicted cases.txt"
	[ ! -e "$beside/rpkg.sha256" ] || fail "$flag wrote MIR beside a conflict"
done
# With `-merge`, as we have it, Git takes one side and leaves no marker, but its index still has both.
printf '%s\n' 'len 00 miri' 'len 01020304' >"$cases"
for stage in 1 2 3; do printf '100644 %s %s\t%s\n' "$(git hash-object -w "$cases")" "$stage" "$cases"; done |
	git update-index --index-info
cp "$cases" "$work/cases"
for words in "--stale" "--affected" "--affected test_cases" "test_cases"; do
	# shellcheck disable=SC2086 # They are words.
	if "$snek" prove --write $words >"$work/log" 2>&1; then fail "$words took one side of cases.txt"; fi
	says "two sides: $cases"
	cmp "$cases" "$work/cases" || fail "$words changed one side of cases.txt"
done
git add "$cases"
"$snek" prove --write --stale >"$work/log" 2>&1 || fail "--stale of resolved cases"
grep -qx 'len 01020304 4' "$cases" || fail "--stale wrote no answer to resolved cases"
stale ''
git rm -qf --cached "$cases"
rm -r rattle/test_cases
rm "$beside/rpkg.sha256"
"$snek" prove --write --stale >"$work/log" 2>&1 || fail "--stale after the conflict"
diff -r rattle "$work/fresh" >&2 || fail "--stale wrote other files after the conflict"
sed -i 's/2 \* x as u64/x as u64 * 2/' "$double"
rm -r "$beside" && cp -r "$work/beside" "$beside"
cp "$work/lines" "$lines"
sed -i 1d "$double"
"$snek" prove --check >"$work/log" 2>&1 || fail "--check of the old sources again"

# The same files again take that pass and say what it said, until something asks for more, another file is there, or the MIR is gone.
checked='nothing changed since this host checked all of this'
again() { "$snek" prove --check "$@" >"$work/log" 2>&1 || fail "--check $* again"; }
again
says "$checked"
says 'rattle/test_shipped: proven'
# Even a pass has to check the compiler from its first block to its last. Keep the real toolchain read-only.
if [ "$(uname -m)" = x86_64 ]; then
	changed=$work/changed/snek/rattle/$RATTLE_COMMIT
	private_lib=$changed/${STDLIB##*/}
	mkdir -p "$changed"
	for entry in "$XDG_CACHE_HOME/snek"/*; do
		name=${entry##*/}
		if [ "$name" != rattle ]; then ln -s "$entry" "$work/changed/snek/$name"; fi
	done
	ln -s "$RATTLE_CACHE/src" "$changed/src"
	library "$changed"
	XDG_CACHE_HOME=$work/changed again
	says "$checked"
	size=$(stat -c %s "$private_lib/rattle")
	for at in 0 "$((size / 2))" "$((size - 1))"; do
		chmod u+w "$private_lib/rattle"
		cp "$STDLIB/rattle" "$private_lib/rattle"
		python3 -c 'import sys
with open(sys.argv[1], "r+b") as f:
    f.seek(int(sys.argv[2]))
    byte = f.read(1)[0]
    f.seek(-1, 1)
    f.write(bytes([byte ^ 1]))' "$private_lib/rattle" "$at"
		if XDG_CACHE_HOME=$work/changed "$snek" prove --check >"$work/log" 2>&1; then fail "a pass with a changed compiler"; fi
		silent "$checked"
		says 'differs from the pinned library'
	done
	cp "$STDLIB/rattle" "$private_lib/rattle"
	XDG_CACHE_HOME=$work/changed again
	# So is any other file of it, for a look, for a run and for a check of the whole cache.
	theorem=$(basename "$(find "$private_lib/crates" -name '*.theorem' | sort | head -n 1)")
	for file in "crates/$theorem" "$(cd "$private_lib" && find checked_logic -type f | sort | head -n 1)"; do
		echo >>"$private_lib/$file"
		for command in 'prove --check' 'prove test_double' 'prove --hosted --tests test_double' 'prove --no-cache --hosted --tests test_double' status; do
			# shellcheck disable=SC2086 # Each is a few words.
			if XDG_CACHE_HOME=$work/changed "$snek" $command >"$work/log" 2>&1; then fail "$command with a changed $file"; fi
			says 'differs from the pinned library'
		done
		if XDG_CACHE_HOME=$work/changed "$snek" cache verify >"$work/log" 2>&1; then fail "a changed $file was verified"; fi
		says 'differs from the pinned library'
		cp "$STDLIB/$file" "$private_lib/$file"
	done
fi
again --recheck
silent "$checked"
SNEK_NO_CACHE=1 again
silent "$checked"
again --json
silent "$checked"
again --no-cache
silent "$checked"
says ', 0 reused'
again
says "$checked"
rm "$package"
again
silent "$checked"
cmp "$package" "$work/package" || fail "--check left no package"
again
says "$checked"
echo 'fn wrong() -> u8 ensures { result ≡ 1 } { 0 }' >rattle/test_double/src/wrong.rt
echo 'mod wrong;' >>"$double"
if "$snek" prove --check >"$work/log" 2>&1; then fail "--check took the pass of other files"; fi
silent "$checked"
rm rattle/test_double/src/wrong.rt
sed -i '$d' "$double"
again
says "$checked"
# Of a program that shows nothing, the package is only compared by its hash.
sed -i '/^shown/d' rattle/test_shipped/snek.toml
"$snek" prove --write >"$work/log" 2>&1 || fail "--write of what shows nothing"
again
silent "$checked"
for file in rpkg.sha256 sources.sha256; do
	cp "$beside/$file" "$work/$file"
	sed -i '1s/^[0-9a-f]*/'"$(printf '0%.0s' {1..64})"'/' "$beside/$file"
	if "$snek" prove --check >"$work/log" 2>&1; then fail "--check passed another $file"; fi
	says "DIFFERS rattle/test_shipped/mir/$file"
	cp "$work/$file" "$beside/$file"
done
cp "$work/snek.toml" rattle/test_shipped/snek.toml
rm -r "$beside" && cp -r "$work/beside" "$beside"
cp "$work/lines" "$lines"
again
says "$checked"

# Tracked proofs recheck the sources of a dependency even when only a comment changes.
sed -i '1i // A comment.' "$double"
prove || fail "a comment"
says 'test_double.theorem'
silent 'test_program.theorem'
silent 'test_program.mir'
status explain
says 'ran test_double.theorem: changed: rattle/test_double/src/lib.rt'

sed -i 's/x as u64 \* 2/2 * (x as u64)/' "$double"
prove || fail "another body for the same contract"
silent 'test_program.theorem'
says 'test_program.mir'

sed -i 's/result ≡ 2 \* x/result ≡ x * 2/' "$double"
status status
says 'rattle/test_program mir: stale (was proven; '
prove || fail "another contract"
says 'test_program.theorem'

# A trial shows nothing for sure, also if it starts from what an earlier one left.
rm "$mir"
sed -i 's/result ≡ x \* 2/result ≡ 2 * x/' "$double"
sed -i 's/double(3) as u8/double(3) as u8 + 0/' "$program"
"$snek" check rattle/test_program >"$work/log" 2>&1 || fail "a trial"
says 'trial passed, which proves nothing'
silent 'proven'
none_proven
sed -i 's/result ≡ 6/result ≡ 7/' "$program"
if "$snek" check rattle/test_program >"$work/log" 2>&1; then fail "a trial passed a false contract after a true one"; fi
says 'goal returns'
if "$snek" check rattle/test_program --only no_such >"$work/log" 2>&1; then fail "a trial of nothing passed"; fi
printf 'fn other() -> u8\n    ensures { result ≡ 1 }\n{\n    1\n}\n' >>"$program"
"$snek" check rattle/test_program --only other >"$work/log" 2>&1 || fail "a trial of one function that holds"
if "$snek" check rattle/test_program --only other --only main >"$work/log" 2>&1; then fail "a trial left out its second prefix"; fi
says 'goal returns'
# One that a comma adds is as good, and a miss names what there is.
if "$snek" check rattle/test_program --only other,main >"$work/log" 2>&1; then fail "a trial left out what is after a comma"; fi
says 'known.' && says 'goal returns' && says 'main-returns-goal'
if "$snek" check rattle/test_program --only othr >"$work/log" 2>&1; then fail "a trial of nothing passed"; fi
# shellcheck disable=SC2016 # They quote a name.
says 'rattle/test_program has `other`'
sed -i '/^fn other/,$d' "$program"
mkdir -p rattle/test_double/wrapper/{src,proofs}
echo 'deps = ["test_double"]' >rattle/test_double/wrapper/snek.toml
cp rattle/test_program/proofs/Lib.antt rattle/test_double/wrapper/proofs
printf 'fn main() -> u8 {\n    0\n}\n' >rattle/test_double/wrapper/src/main.rt
if "$snek" check rattle/test_double/wrapper --only double >"$work/log" 2>&1; then fail "a wrapper has what it wraps"; fi
says 'snek check rattle/test_double --only double'
rm -r rattle/test_double/wrapper

# AnTT takes each import that `lookup` can print: every module has one of these letters in its path.
mkdir -p "$work/imports"/{src,proofs}
echo >"$work/imports/src/lib.rt"
for letter in e s; do "$snek" lookup "$letter" --limit 999999 || fail "a lookup of $letter"; done >"$work/log"
grep '^from ' "$work/log" | sort -u | awk '{ print $0 " as n" NR }' >"$work/imports/proofs/Lib.antt"
[ "$(wc -l <"$work/imports/proofs/Lib.antt")" -gt 30000 ] || fail "lookup misses most lemmas"
"$snek" check "$work/imports" >"$work/log" 2>&1 || fail "an import of lookup"

# The same for each import of `--crate`: from a crate's specs and lemmas, and from one of another repository. Both are in a checkout
# of their own, and that commit is made here, in the cache that `snek fetch` would put it in, so nothing needs the network or what
# this host has.
far=$work/far
mkdir -p "$work/scoped/rattle/corpus" "$far/rattle/scope_far"/{src,specs,lemmas,proofs} "$work/scoped/rattle/scope_near"/{src,specs,lemmas,proofs}
touch "$far/snek.toml" "$far/rattle/scope_far/snek.toml"
for crate in "$far/rattle/scope_far" "$work/scoped/rattle/scope_near"; do
	echo 'pub fn nothing() {}' >"$crate/src/lib.rt"
	printf '%s\n' 'from Prim.Native.Nat use ℕ' 'pub mod Lemmas' 'pub mod Inner' 'pub from Inner use passed' 'pub in-specs : ℕ' 'in-specs = 0' >"$crate/specs/Lib.antt"
	printf '%s\n' 'from Prim.Native.Nat use ℕ' 'mod Hidden' 'pub from Hidden use shown' 'pub passed : ℕ' 'passed = 0' >"$crate/specs/Inner.antt"
	mkdir "$crate/specs/Inner" "$crate/lemmas/Deep"
	printf '%s\n' 'from Prim.Native.Nat use ℕ' 'pub shown : ℕ' 'shown = 0' 'pub unshown : ℕ' 'unshown = 0' >"$crate/specs/Inner/Hidden.antt"
	# `Deep` comes before the file that names it.
	printf '%s\n' 'from Prim.Native.Nat use ℕ' 'pub mod Deep' 'pub in-lemmas : ℕ' 'in-lemmas = 0' >"$crate/lemmas/Lib.antt"
	printf '%s\n' 'pub mod Under' >"$crate/lemmas/Deep/Lib.antt"
	printf '%s\n' 'from Prim.Native.Nat use ℕ' 'pub in-deep : ℕ' 'in-deep = 0' >"$crate/lemmas/Deep/Under.antt"
	echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' >"$crate/proofs/Lib.antt"
done
git -C "$far" init -q
git -C "$far" add .
git -C "$far" -c user.name=test -c user.email=test@example.com -c commit.gpgsign=false -c core.hooksPath=/dev/null commit -qm far
rev=$(git -C "$far" rev-parse HEAD)
sed '/^\[external\./,/^$/d' snek.toml >"$work/scoped/snek.toml"
printf '\n[external.scope_far]\ngit = "https://example.invalid/far"\nrev = "%s"\npath = "rattle/scope_far"\n' "$rev" >>"$work/scoped/snek.toml"
echo 'deps = ["scope_far"]' >"$work/scoped/rattle/scope_near/snek.toml"
git -C "$work/scoped" init -q
scoped() { (cd "$work/scoped" && CARGO_MANIFEST_DIR=$work/scoped "$snek" "$@"); }
[ ! -e "$work/cache/snek/git" ] || fail "the cache has a commit before this"
if scoped lookup --crate scope_near Rattle.scope >"$work/log" 2>&1; then fail "a lookup without a commit that it needs"; fi
# shellcheck disable=SC2016 # They quote a command.
says 'run `snek fetch --sources`'
[ ! -e "$work/cache/snek/git" ] || fail "a lookup fetched"
mkdir "$work/cache/snek/git"
mv "$far" "$work/cache/snek/git/$rev"
scoped lookup --crate scope_near Rattle.scope --limit 999999 >"$work/log" || fail "a lookup of a crate"
grep '^from ' "$work/log" | sort >"$work/found"
for crate in scope_far scope_near; do
	printf "from Rattle.$crate.specs%s\n" ' use in-specs' '.Inner use passed' '.Inner use shown' '.Lemmas use in-lemmas' '.Lemmas.Deep.Under use in-deep'
done | sort | diff - "$work/found" >"$work/log" || fail "the imports of a crate and of what it uses"
awk '{ print $0 " as n" NR }' "$work/found" >>"$work/scoped/rattle/scope_near/proofs/Lib.antt"
scoped check rattle/scope_near >"$work/log" 2>&1 || fail "an import of a lookup of a crate"
# It does take each: one that no module makes public is refused.
echo 'from Rattle.scope_far.specs.Inner.Hidden use unshown' >>"$work/scoped/rattle/scope_near/proofs/Lib.antt"
if scoped check rattle/scope_near >"$work/log" 2>&1; then fail "AnTT took a private module"; fi
"$snek" lookup length append >"$work/log" || fail "a lookup"
says 'from std.List use length-append'
"$snek" lookup some >"$work/log" || fail "a lookup of a constructor"
says 'from std.Option use some'
"$snek" lookup slice split_at >"$work/log" || fail "a lookup of a contract"
says 'requires { middle ≤ length self.now }'
if "$snek" lookup no_such_lemma >"$work/log"; then fail "a lookup found nothing and passed"; fi

touch "${mir%.mir}"
if prove; then fail "a false contract was proven"; fi
# shellcheck disable=SC2016 # They quote a name.
says 'rattle/test_program/src/main.rt:3:1: `main` has goals'
says 'rattle/test_program: FAILED at test_program.theorem'
none_proven
[ ! -e "${mir%.mir}" ] || fail "the executable of an older verdict is still there"
sed -i 's/result ≡ 7/result ≡ 6/' "$program"
prove || fail "the true contract again"
[ -s "$mir" ] || fail "no MIR again"

# The crate above is proven against the contract, whose own theorem fails.
sed -i 's/2 \* (x as u64)/3 * (x as u64)/' "$double"
sed -i 's/ + 0/ + 0 + 0/' "$program"
if prove; then fail "a false contract of a library was proven"; fi
grep -qE '^passed .* test_program.theorem' "$work/log" || fail "the crate above waited for the theorem below"
says 'rattle/test_double: FAILED at test_double.theorem'
says 'rattle/test_program: FAILED at test_double.theorem'
none_proven
sed -i 's/3 \* (x as u64)/2 * (x as u64)/' "$double"
prove || fail "the true body again"

# Each file in the cache is checked, whether a step still needs it or not.
objects=("$work/cache/snek/objects"/* "$work/cache/snek/unpacked"/*)
chmod u+w "${objects[@]}"
for object in "${objects[@]}"; do
	printf X | dd of="$object" bs=1 seek="$(($(stat -c %s "$object") / 2))" conv=notrunc status=none
done
rm "$mir"
none_proven
if "$snek" cache verify >"$work/log" 2>&1; then fail "a damaged cache was verified"; fi
says 'damaged objects/'
says 'damaged unpacked/'
prove || fail "after its cache was damaged"
says ', 0 reused'
cmp <("$snek" status rattle/test_program --target mir) <(echo "rattle/test_program mir: proven (Rattle's MIR, $(sha256sum "$mir" | head -c 12))") ||
	fail "it isn't proven again"
truncate -s 20 "$work/cache/snek/steps"/*
rm "$mir"
none_proven

prove --unproved || fail "a build without proofs"
says 'compiled, and unproved'
silent ': proven'
runs test_program-unproved
none_proven

prove || fail "after its entries were cut off"

# What is deleted runs again, and gives the same bytes.
"$snek" cache prune --cache-gb 0 >"$work/log" 2>&1 || fail "a prune"
says ', and 0 MB are left'
mv "$mir" "$work/before"
none_proven
prove || fail "after its cache was deleted"
says ', 0 reused'
cmp "$mir" "$work/before" || fail "it has other bytes after its cache was deleted"
"$snek" cache verify >"$work/log" 2>&1 || fail "a whole cache wasn't verified"
silent 'damaged'
# A run that adds to the cache deletes what is over its limit, and nothing that it uses itself.
sed -i '1i // One more comment.' "$double"
SNEK_CACHE_GB=0 prove || fail "a run with no room for what it doesn't use"
silent "didn't tidy"
prove || fail "the same with room"
says '0 steps ran'
sed -i '1d' "$double"
prove || fail "without that comment"
says 'test_double.theorem'

tests() { "$snek" prove --tests rattle/test_double >"$work/log" 2>&1; }
if tests; then fail "a crate without tests passed them"; fi
printf '#[test]\nfn doubles() {\n    assert!(double(3) == 6);\n}\n' >>"$double"
tests || fail "a passing test"
if [ "$(uname -m)" = x86_64 ]; then made="Rattle's own binary"; else made=mir2llvm; fi
says "rattle/test_double: tested ($made)"
sed -i 's/double(3) == 6/double(3) == 7/' "$double"
if tests; then fail "a failing test passed"; fi
says '0 passed, 1 failed'
silent "can't read"

sed -i '/#\[test\]/,$d' "$double"

# A test sees a body below that no contract speaks of.
mkdir -p rattle/test_above/{src,proofs}
echo 'deps = ["test_double"]' >rattle/test_above/snek.toml
cp rattle/test_double/proofs/Lib.antt rattle/test_above/proofs
printf 'pub fn number() -> u8 {\n    1\n}\n' >>"$double"
printf '#[test]\nfn is_one() {\n    assert!(test_double::number() == 1);\n}\n' >rattle/test_above/src/lib.rt
above() { "$snek" prove --tests rattle/test_double rattle/test_above >"$work/log" 2>&1; }
above || fail "a passing test of a crate below"
sed -i 's/^    1$/    2/' "$double"
if above; then fail "a test ran with an old body of a crate below"; fi
says '0 passed, 1 failed'

# A crate that is given beside a program on it keeps its own dependencies, in any order.
mkdir -p rattle/test_top/{src,proofs}
echo 'deps = ["test_above"]' >rattle/test_top/snek.toml
cp rattle/test_double/proofs/Lib.antt rattle/test_top/proofs
printf 'pub fn four() -> u64 {\n    test_double::double(2)\n}\n' >>rattle/test_above/src/lib.rt
printf 'fn main() -> u8 {\n    let _ = test_above::four();\n    0\n}\n' >rattle/test_top/src/main.rt
for crates in 'rattle/test_above rattle/test_top' 'rattle/test_top rattle/test_above'; do
	for command in check prove; do
		# shellcheck disable=SC2086 # They are words.
		"$snek" "$command" $crates >"$work/log" 2>&1 || fail "$command $crates"
		says 'rattle/test_above: '
		says 'rattle/test_top: '
	done
done
rm -r rattle/test_top

# A crate that is a program and also a library of another one has one record, of the program.
printf 'fn main() -> u8 {\n    0\n}\n' >rattle/test_double/src/main.rt
"$snek" prove >"$work/log" 2>&1 || fail "two programs, one of which uses the other as a library"
echo '// Another comment.' >>"$double"
"$snek" prove --out "$work/out" >"$work/log" 2>&1 || fail "the same with a comment"
[ -s "$work/out/test_double.mir" ] || fail "--out has no MIR"
"$snek" explain test_double >"$work/log"
says 'ran test_double.theorem: changed: rattle/test_double/src/lib.rt'
silent 'the command'
if "$snek" prove --write test_double >"$work/log" 2>&1; then fail "--write took a crate that we don't translate"; fi

for words in 'prove no_such' 'prove test_program ./rattle' 'status --target wasm32' 'prove --unproven test_program' 'prove --tests rattle/test_program/..'; do
	# shellcheck disable=SC2086 # They are words.
	if "$snek" $words >"$work/log" 2>&1; then fail "snek $words passed"; fi
done

# The C functions of a crate are proven too, whichever of the runtime's types they use: Rattle asks for a proof of those, and refuses
# one of any other.
cp -r "$here"/rattle/{ffi_free,ffi_parked,ffi_runtime,history} rattle/
goals() { sed -n 's/^pub ffi_runtime-\(.*\)-is_parametric .*/\1/p' "rattle/$1_c/proofs/Invariants.antt" 2>/dev/null | paste -sd' '; }
exported() {
	mkdir -p "rattle/$1"/{src,proofs}
	cp rattle/test_double/proofs/Lib.antt "rattle/$1/proofs"
	printf '[rs]\nexports = [%s]\nno-interp-reason = "These fixtures only need the C functions."\n' "$2" >"rattle/$1/snek.toml"
	{ printf '#![total]\n' && cat; } >"rattle/$1/src/lib.rt"
	{ cat "rattle/$1/src/lib.rt" && printf '\nfn main() {}\n'; } >"rattle/$1/src/main.rt"
}
exported ffi_plain '"ffi_plain::double"' <<'RATTLE'
pub fn double(x: u32) -> u64 { x as u64 * 2 }
RATTLE
exported ffi_handle '"ffi_handle::impl-Counter::new", "ffi_handle::impl-Counter::set"' <<'RATTLE'
#[derive(Drop)]
pub struct Counter { count: u32 }
impl Counter {
    pub fn new(count: u32) -> Counter { Counter { count } }
    pub fn set(&mut self, count: u32) { self.count = count; }
}
RATTLE
exported ffi_part '"ffi_part::impl-Pair::new", "ffi_part::impl-Pair::first"' <<'RATTLE'
#[derive(Drop)]
pub struct Counter { count: u32 }
#[derive(Drop)]
pub struct Pair { one: Counter }
impl Pair {
    pub fn new(count: u32) -> Pair { Pair { one: Counter { count } } }
    pub fn first(&mut self) -> &Counter { &self.one }
}
RATTLE
exported ffi_read '"ffi_read::impl-Counter::new", "ffi_read::impl-Counter::twice"' <<'RATTLE'
#[derive(Drop)]
pub struct Counter { count: u32 }
impl Counter {
    pub fn new(count: u32) -> Counter { Counter { count } }
    pub fn twice(&self) -> u64 { self.count as u64 * 2 }
}
RATTLE
exported ffi_lend '"ffi_lend::impl-Page::new", "ffi_lend::impl-Page::bytes"' <<'RATTLE'
#[derive(Drop)]
pub struct Page { bytes: [u8; 4] }
impl Page {
    pub fn new(bytes: [u8; 4]) -> Page { Page { bytes } }
    pub fn bytes(&self) -> &[u8] { &self.bytes }
}
RATTLE
exported ffi_text '"ffi_text::size"' <<'RATTLE'
pub fn size(text: &str) -> usize { text.len() }
RATTLE
exported ffi_bytes '"ffi_bytes::size"' <<'RATTLE'
pub fn size(bytes: &[u8]) -> usize { bytes.len() }
RATTLE
exported ffi_kept '"ffi_kept::reader", "ffi_kept::next"' <<'RATTLE'
#[derive(Drop)]
pub struct Reader<'a> { rest: &'a [u8] }
impl<'a> Reader<'a> {
    pub fn from_parts(rest: &'a [u8]) -> Reader<'a> { Reader { rest } }
    pub fn into_parts(self) -> &'a [u8] { self.rest }
}
pub fn reader(bytes: &[u8]) -> Reader<'_> { Reader { rest: bytes } }
pub fn next(reader: &mut Reader<'_>) -> Option<u8> {
    match reader.rest {
        [first, rest @ ..] => {
            reader.rest = rest;
            Some(*first)
        }
        _ => None,
    }
}
RATTLE
printf '[ffi]\nparts = { "ffi_kept::Reader" = "u8" }\n' >>rattle/ffi_kept/snek.toml
crates=(ffi_plain ffi_handle ffi_part ffi_read ffi_lend ffi_text ffi_bytes ffi_kept)
"$snek" prove --write "${crates[@]}" >"$work/log" 2>&1 || fail "the crates to write C functions for"
for crate in "${crates[@]}"; do
	"$snek" ffi "$crate" --lang c >"$work/log" 2>&1 || fail "the C functions of $crate"
done
# What an earlier run wrote for more functions goes, unless it is someone's own.
stale=rattle/ffi_plain_c/proofs/Invariants.antt
echo '-- By hand.' >"$stale"
if "$snek" ffi ffi_plain --lang c >"$work/log" 2>&1; then fail "a proof by hand was taken for ours"; fi
[ -e "$stale" ] || fail "a proof by hand was deleted"
cp rattle/ffi_bytes_c/proofs/Invariants.antt "$stale"
"$snek" ffi ffi_plain --lang c >"$work/log" 2>&1 || fail "the C functions of ffi_plain again"
[ ! -e rattle/ffi_plain_c/proofs/Invariants.antt ] || fail "a proof about the runtime's types for plain values"
# C can borrow any handle with its `_as_ref`, which begins a use of it.
[ "$(goals ffi_handle)" = cross-Packed ] || fail "ffi_handle has the proofs of $(goals ffi_handle)"
[ "$(goals ffi_part)" = cross-Packed ] || fail "ffi_part has the proofs of $(goals ffi_part)"
[ "$(goals ffi_read)" = 'cross-Packed cross-Single' ] || fail "ffi_read has the proofs of $(goals ffi_read)"
[ "$(goals ffi_lend)" = cross-Packed ] || fail "ffi_lend has the proofs of $(goals ffi_lend)"
[ ! -e rattle/ffi_text_c/proofs/Invariants.antt ] || fail "a proof about the runtime's types for a text alone"
[ "$(goals ffi_bytes)" = cross-Packed ] || fail "ffi_bytes has the proofs of $(goals ffi_bytes)"
[ "$(goals ffi_kept)" = 'cross-Packed cross-Single object-Shared retained-State' ] || fail "ffi_kept has the proofs of $(goals ffi_kept)"
"$snek" prove "${crates[@]/%/_c}" >"$work/log" 2>&1 || fail "the C functions"
for crate in "${crates[@]}"; do says "rattle/${crate}_c: proven"; done

echo "snek passes"
