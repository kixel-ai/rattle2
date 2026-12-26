#!/usr/bin/env bash
# release.sh PLATFORM VERSION OUT
#
# Builds `snek` on this host for x86_64-linux, aarch64-linux, aarch64-darwin or x86_64-windows, and writes the archive
# OUT/snek-PLATFORM.tar.gz with just the executable in it. Those for Linux need no library of the host.
set -euo pipefail

platform=$1 version=$2
mkdir -p "$3"
out=$(cd "$3" && pwd)
cd "$(dirname "$0")/.."

program=snek
case $platform in
x86_64-linux) target=x86_64-unknown-linux-musl ;;
aarch64-linux) target=aarch64-unknown-linux-musl ;;
aarch64-darwin) target=aarch64-apple-darwin ;;
x86_64-windows) target=x86_64-pc-windows-msvc program=snek.exe ;;
*) echo "error: no release for $platform" >&2 && exit 1 ;;
esac

SNEK_VERSION=$version cargo build --release --locked -p snek --target "$target"
tar -czf "$out/snek-$platform.tar.gz" -C "${CARGO_TARGET_DIR:-target}/$target/release" "$program"
echo "wrote $out/snek-$platform.tar.gz"
