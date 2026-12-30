#!/usr/bin/env bash
# release.sh PLATFORM VERSION OUT
#
# Builds `snek` on this host for x86_64-linux, aarch64-linux, aarch64-darwin or x86_64-windows, and writes the archive
# OUT/snek-PLATFORM.tar.gz, or .zip for Windows, with the executable and its license texts in it. Those for Linux need no library of the host.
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
built=${CARGO_TARGET_DIR:-target}/$target/release
case $platform in
# Explorer, Expand-Archive and winget take no .tar.gz. Git for Windows has no `zip`.
x86_64-windows)
	archive=$out/snek-$platform.zip
	python3 -m zipfile -c "$archive" "$built/$program" COPYRIGHT LICENSE-APACHE LICENSE-MIT
	;;
*)
	archive=$out/snek-$platform.tar.gz
	tar -czf "$archive" -C "$built" "$program" -C "$PWD" COPYRIGHT LICENSE-APACHE LICENSE-MIT
	;;
esac
echo "wrote $archive"
