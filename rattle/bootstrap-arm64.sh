#!/usr/bin/env bash
# bootstrap-arm64.sh PACKAGES OUTPUT
#
# Builds the native ARM64 compiler, which no proof covers. Linux gets one static executable that needs no library or loader of the
# host. macOS gets a native Mach-O executable with its own LC_UUID.
# PACKAGES is the folder that `packages.sh` wrote, of which this reads `rattle.hosted.json` and `antt.shims`.
# Run it in the bootstrap shell on Linux, or the LLVM shell on macOS.
set -euo pipefail

[ $# = 2 ] || {
	echo "usage: $0 PACKAGES OUTPUT" >&2; exit 2
}
case "$(uname -s):$(uname -m)" in
Linux:aarch64 | Darwin:arm64) ;;
*)
	echo "error: this bootstrap must run on ARM64 Linux or ARM64 macOS" >&2; exit 1
	;;
esac
bootstrap=$(realpath "$1")
output=$(realpath -m "$2")

case "$(uname -s)" in
Darwin)
	target=$(rustc --print host-tuple)
	link_args=()
	;;
Linux)
	target=aarch64-unknown-linux-musl
	: "${MIR2LLVM_MUSL:?run this in the bootstrap dev shell}"
	link_args=(--musl "$MIR2LLVM_MUSL")
	unwind=$(rustc --print sysroot)/lib/rustlib/$target/lib/self-contained/libunwind.a
	;;
*)
	echo "error: unsupported host $(uname -s)" >&2
	exit 1
	;;
esac

cd "$(dirname "$0")/.."
pins=$(rattle/snek.sh pins)
eval "$pins"
commit=$RATTLE_COMMIT
case "$commit" in
3237c1496bb7566637d2bacf51c67d8c984d4e56 | 02de178b9799f273b1f11f84d6f565fd8d326263)
	# These pins cannot build AnTT for another host. This later fork revision keeps their
	# compiler and AnTT sources and adds only the static ARM64 bootstrap.
	commit=3956803f0f04276b4a9d2f5acd49ad5a40f0605e
	;;
esac
work=$(mktemp -d "${TMPDIR:-/tmp}/rattle-arm64.XXXXXX")
trap 'rm -rf "$work"' EXIT
git init -q "$work/source"
git -C "$work/source" fetch -q --depth 1 https://github.com/kixel-ai/rattle "$commit"
git -C "$work/source" checkout -q FETCH_HEAD

# Rust's messages have fixed names for these folders, so that a compiler made in another one has the same bytes. AnTT keeps a hash
# of the flags that Cargo has, and the paths of this run would change it. So only rustc gets these.
# Cargo names files by the folder that it is given, so that has to be the one below, without links.
CARGO_HOME=$(realpath -m "${CARGO_HOME:-$HOME/.cargo}")
export CARGO_HOME
mkdir "$work/bin"
printf '#!%s\nexec %q "$@" %q %q %q\n' "$BASH" "$(command -v rustc)" \
	"--remap-path-prefix=$CARGO_HOME=/cargo" \
	"--remap-path-prefix=$(rustc --print sysroot)=/rust" \
	"--remap-path-prefix=$(realpath "$work/source")=/rattle" >"$work/bin/rustc"
chmod +x "$work/bin/rustc"
(cd "$work/source/rattle" && PATH=$work/bin:$PATH TARGET=$target bootstrap/build-static.sh "$bootstrap/antt.shims" "$work/libantt.a") >&2
# The first of what may differ between two builds.
sha256sum "$work/libantt.a" >&2

cargo build --release -p mir2llvm --example hosted
# As 64 modules, whatever the host has, since their number changes the bytes.
if [ "$(uname -s)" = Linux ]; then libraries=("$work/libantt.a" "$unwind"); else libraries=("$work/libantt.a"); fi
"${CARGO_TARGET_DIR:-target}/release/examples/hosted" "${link_args[@]}" "$bootstrap/rattle.hosted.json" rattle::main \
	64 "$output" "${libraries[@]}"
llvm-strip --strip-debug "$output"
if [ "$(uname -s)" = Linux ]; then
	rattle/static.sh "$output"
else
	rattle/darwin.sh "$output" rattle-darwin
fi
sha256sum "$output"
