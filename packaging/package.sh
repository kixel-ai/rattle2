#!/usr/bin/env bash
# package.sh PLATFORM VERSION OUT
#
# Writes the .deb and the .rpm of x86_64-linux or aarch64-linux to OUT, with the executable that is in OUT/snek-PLATFORM.tar.gz,
# so that all three have the same bytes. It needs `nfpm`.
set -euo pipefail

platform=$1 version=$2
out=$(cd "$3" && pwd)
cd "$(dirname "$0")/.."

[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "error: $version isn't a version such as 0.1.0" >&2 && exit 1; }
case $platform in
x86_64-linux) deb=amd64 rpm=x86_64 ;;
aarch64-linux) deb=arm64 rpm=aarch64 ;;
*) echo "error: no package for $platform" >&2 && exit 1 ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xzf "$out/snek-$platform.tar.gz" -C "$work" snek

# `nfpm` takes the names of Debian for both.
export VERSION=$version ARCH=$deb BINARY_PATH=$work/snek
nfpm package --config packaging/snek/nfpm.yaml --packager deb --target "$out/snek_${version}_$deb.deb"
nfpm package --config packaging/snek/nfpm.yaml --packager rpm --target "$out/snek-$version-1.$rpm.rpm"
