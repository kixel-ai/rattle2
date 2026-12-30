#!/usr/bin/env bash
# bootstrap-arm64-tools.sh PACKAGES OUTPUT
#
# Compiles the unproved tools from the MIR that `packages.sh` wrote on ARM64, each as a native executable, and keeps the MIR of ours
# beside them. `rattle_format` is Rattle's own, whose source is as fixed as the compiler's, so nothing compiles that again. It runs in the same shell as bootstrap-arm64.sh.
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
repo=$(realpath "$(dirname "$0")/..")

case "$(uname -s)" in
Darwin)
	link_args=()
	sysroot=$(rustc --print sysroot)
	cargo_home=$(realpath "${CARGO_HOME:-$HOME/.cargo}")
	export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$repo=/snek --remap-path-prefix=$cargo_home=/cargo --remap-path-prefix=$sysroot=/rust"
	;;
Linux)
	: "${MIR2LLVM_MUSL:?run this in the bootstrap dev shell}"
	link_args=(--musl "$MIR2LLVM_MUSL")
	;;
*)
	echo "error: unsupported host $(uname -s)" >&2; exit 1
	;;
esac

cd "$(dirname "$0")/.."
mkdir -p "$output"
cargo build --release -p mir2llvm --example hosted
for tool in join hosted_mir mirtext interpret lines rattle_format; do
	[ "$tool" = rattle_format ] || cp "$bootstrap/$tool.hosted.json" "$output/"
	"${CARGO_TARGET_DIR:-target}/release/examples/hosted" "${link_args[@]}" "$bootstrap/$tool.hosted.json" "$tool::main" \
		64 "$output/$tool"
	llvm-strip --strip-debug "$output/$tool"
	if [ "$(uname -s)" = Linux ]; then
		rattle/static.sh "$output/$tool"
	else
		rattle/darwin.sh "$output/$tool" "rattle-$tool"
	fi
	sha256sum "$output/$tool"
done
