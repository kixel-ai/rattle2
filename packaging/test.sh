#!/usr/bin/env bash
# test.sh
#
# Tests package.sh and render-brew.py on archives with a script for `snek`. `release.yml` installs the packages of the real one.
# It runs in `nix develop .#packaging`.
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() {
	echo "FAIL: $*" >&2
	exit 1
}
# same WHAT EXPECTED ACTUAL
same() { [ "$2" = "$3" ] || fail "$1 is"$'\n'"$3"$'\n'"and not"$'\n'"$2"; }
# refuses SAYS COMMAND...: whether it fails and names why.
refuses() {
	local says=$1
	shift
	if "$@" >"$work/log" 2>&1; then fail "it passed: $*"; fi
	grep -qF -- "$says" "$work/log" || fail "$* doesn't say: $says"
}

release=$work/release
mkdir "$release"
for platform in x86_64-linux aarch64-linux aarch64-darwin; do
	mkdir "$work/$platform"
	printf '#!/bin/sh\necho %s\n' "$platform" >"$work/$platform/snek"
	chmod 755 "$work/$platform/snek"
	tar -czf "$release/snek-$platform.tar.gz" -C "$work/$platform" snek -C "$PWD" COPYRIGHT LICENSE-APACHE LICENSE-MIT
done

files="-rw-r--r-- /usr/share/doc/snek/COPYRIGHT
-rw-r--r-- /usr/share/doc/snek/LICENSE-APACHE
-rw-r--r-- /usr/share/doc/snek/LICENSE-MIT
-rwxr-xr-x /usr/bin/snek
drwxr-xr-x /usr/share/doc/snek"
for names in "x86_64-linux amd64 x86_64" "aarch64-linux arm64 aarch64"; do
	read -r platform debian redhat <<<"$names"
	packaging/package.sh "$platform" 1.2.3 "$release"

	deb=$release/snek_1.2.3_$debian.deb
	# shellcheck disable=SC2016 # dpkg-deb expands them.
	same "$deb" "snek 1:1.2.3 $debian ca-certificates, curl, git; gcc" \
		"$(dpkg-deb --show --showformat='${Package} ${Version} ${Architecture} ${Depends}; ${Recommends}' "$deb")"
	same "the files of $deb" "$files" \
		"$(dpkg-deb --contents "$deb" | awk '{ sub(/^\./, "", $6); sub(/\/$/, "", $6); print $1, $6 }' |
			grep -vE ' (|/usr|/usr/bin|/usr/share|/usr/share/doc)$' | LC_ALL=C sort)"
	dpkg-deb --extract "$deb" "$work/deb-$debian"
	cmp "$work/deb-$debian/usr/bin/snek" "$work/$platform/snek"

	rpm=$release/snek-1.2.3-1.$redhat.rpm
	same "$rpm" "snek 1:1.2.3-1 $redhat MIT OR Apache-2.0" \
		"$(rpm --dbpath "$work/rpmdb" -qp --queryformat '%{NAME} %{EPOCH}:%{VERSION}-%{RELEASE} %{ARCH} %{LICENSE}' "$rpm")"
	same "what $rpm requires" $'ca-certificates\ncurl\ngit' "$(rpm --dbpath "$work/rpmdb" -qp --requires "$rpm" | grep -v '^rpmlib(' | LC_ALL=C sort)"
	same "what $rpm recommends" gcc "$(rpm --dbpath "$work/rpmdb" -qp --recommends "$rpm")"
	same "the files of $rpm" "$files" \
		"$(rpm --dbpath "$work/rpmdb" -qp --queryformat '[%{FILEMODES:perms} %{FILENAMES}\n]' "$rpm" | LC_ALL=C sort)"
	same "the executable of $rpm" "$(sha256sum <"$work/$platform/snek" | cut -d' ' -f1)" \
		"$(rpm --dbpath "$work/rpmdb" -qp --queryformat '[%{FILENAMES} %{FILEDIGESTS}\n]' "$rpm" | sed -n 's|^/usr/bin/snek ||p')"
done
refuses "no package for aarch64-darwin" packaging/package.sh aarch64-darwin 1.2.3 "$release"
refuses "1.2 isn't a version" packaging/package.sh x86_64-linux 1.2 "$release"

packaging/render-brew.py 1.2.3 "$release" >"$work/snek.rb"
ruby -c "$work/snek.rb" >/dev/null
# What Homebrew would read on each platform.
ruby packaging/read-brew.rb "$work/snek.rb" >"$work/read"
same "what the formula gets" "$(
	for platform in aarch64-darwin aarch64-linux x86_64-linux; do
		echo "$platform https://github.com/kixel-ai/snek/releases/download/snek-v1.2.3/snek-$platform.tar.gz" \
			"$(sha256sum <"$release/snek-$platform.tar.gz" | cut -d' ' -f1)"
	done
)" "$(cat "$work/read")"
refuses "1.2 isn't a version" packaging/render-brew.py 1.2 "$release"
rm "$release/snek-aarch64-linux.tar.gz"
refuses "snek-aarch64-linux.tar.gz" packaging/render-brew.py 1.2.3 "$release"
refuses "snek-aarch64-linux.tar.gz" packaging/package.sh aarch64-linux 1.2.3 "$release"
echo "the packages and the formula are as they should be"
