#!/usr/bin/env bash
# test.sh
#
# Tests apt/publish.sh and rpm/publish.sh on folders, with keys that it makes and packages of a script for `snek`. It runs in
# `nix develop .#repos`. The clients here are `apt-get` and what `dnf` checks with. No test uses the network.
set -euo pipefail

cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'gpgconf --homedir "$tmp/keys" --kill all || true; rm -rf "$tmp"' EXIT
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
	if "$@" >"$tmp/log" 2>&1; then fail "it passed: $*"; fi
	grep -qF -- "$says" "$tmp/log" || fail "$* doesn't say: $says"$'\n'"$(cat "$tmp/log")"
}
# state FOLDER: the hash of each file there.
state() { (cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0r sha256sum); }

mkdir -m 700 "$tmp/keys"
make_key() {
	GNUPGHOME=$tmp/keys gpg --batch --quiet --pinentry-mode loopback --passphrase 'a pass phrase' \
		--quick-generate-key "$1 <$1@example.invalid>" rsa4096 sign never
}
export_keys() {
	GNUPGHOME=$tmp/keys gpg --batch --pinentry-mode loopback --passphrase 'a pass phrase' --armor --export-secret-keys "$@"
}
make_key ours
make_key other
SIGNING_KEY=$(export_keys ours)
export SIGNING_KEY SIGNING_PASSWORD='a pass phrase'

# packages VERSION TEXT: the packages of a release, in $tmp/VERSION-TEXT.
packages() {
	local version=$1 text=$2 out=$tmp/$1-$2 platform
	mkdir -p "$out/bin"
	for platform in x86_64-linux aarch64-linux; do
		printf '#!/bin/sh\necho %s %s\n' "$platform" "$text" >"$out/bin/snek"
		chmod 755 "$out/bin/snek"
		tar -czf "$out/snek-$platform.tar.gz" -C "$out/bin" snek
		packaging/package.sh "$platform" "$version" "$out" >/dev/null
	done
}
packages 1.2.3 first
packages 1.2.3 changed
packages 1.2.4 second

# --- APT

apt=$tmp/apt
mkdir -p "$apt/pool"
infra/apt/publish.sh "$tmp/1.2.3-first" "$apt" >/dev/null
(cd "$apt" && sha256sum dists/stable/main/*/by-hash/*/* >"$tmp/old-apt")
infra/apt/publish.sh "$tmp/1.2.4-second" "$apt" >/dev/null

(cd "$apt" && sha256sum --check --quiet "$tmp/old-apt")
stable=$apt/dists/stable
grep -qx 'Acquire-By-Hash: yes' "$stable/Release" || fail "Release does not advertise by-hash"
gpgv --quiet --keyring "$apt/snek-keyring.gpg" --output "$tmp/signed" "$stable/InRelease" 2>"$tmp/log" || fail "InRelease: $(cat "$tmp/log")"
gpgv --quiet --keyring "$apt/snek-keyring.gpg" "$stable/Release.gpg" "$stable/Release" 2>"$tmp/log" || fail "Release.gpg: $(cat "$tmp/log")"
cmp "$tmp/signed" "$stable/Release"
# From the signature to the index, and from there to each package.
for arch in amd64 arm64; do
	index=main/binary-$arch
	for it in "$index/Packages" "$index/Packages.gz"; do
		hash=$(awk -v it="$it" '/^[A-Z]/ { ours = $1 == "SHA256:" } ours && $3 == it { print $1 }' "$stable/Release")
		same "the hash of $it" "$hash" "$(sha256sum <"$stable/$it" | cut -d' ' -f1)"
		cmp "$stable/$it" "$stable/$index/by-hash/SHA256/$hash"
	done
	gzip -dc "$stable/$index/Packages.gz" | cmp - "$stable/$index/Packages"
	same "the packages for $arch" "$(
		for version in 1.2.3-first 1.2.4-second; do
			deb=snek_${version%-*}_$arch.deb
			echo "pool/main/s/snek/$deb $(sha256sum <"$tmp/$version/$deb" | cut -d' ' -f1)"
		done
	)" "$(awk '$1 == "Filename:" { name = $2 } $1 == "SHA256:" { print name, $2 }' "$stable/$index/Packages" | LC_ALL=C sort)"
	(cd "$apt" && awk '$1 == "Filename:" { name = $2 } $1 == "SHA256:" { print $2 "  " name }' "$stable/$index/Packages" | sha256sum --check --quiet)
done

# Force a real by-hash fetch. Falling back to a mutable name must fail.
rm "$stable"/main/*/Packages{,.gz}
client() {
	local arch=$1
	shift
	apt-get -qq -o Dir="$tmp/client-$arch" -o Dir::Etc=etc/apt -o Dir::State=var/lib/apt -o Dir::Cache=var/cache/apt \
		-o Dir::State::status="$tmp/client-$arch/status" -o APT::Architecture="$arch" -o APT::Architectures="$arch" \
		-o APT::Sandbox::User= -o APT::Update::Error-Mode=any -o Acquire::Languages=none "$@"
}
for arch in amd64 arm64; do
	host=$tmp/client-$arch
	mkdir -p "$host"/{etc/apt/{apt.conf.d,preferences.d,sources.list.d},var/lib/apt/lists/partial,var/cache/apt/archives/partial}
	touch "$host/status"
	echo "deb [signed-by=$apt/snek-keyring.gpg] copy:$apt stable main" >"$host/etc/apt/sources.list"
	client "$arch" update
	(cd "$host" && client "$arch" download snek && cmp "snek_1%3a1.2.4_$arch.deb" "$tmp/1.2.4-second/snek_1.2.4_$arch.deb")
	(cd "$host" && client "$arch" download snek=1:1.2.3 && cmp "snek_1%3a1.2.3_$arch.deb" "$tmp/1.2.3-first/snek_1.2.3_$arch.deb")
done
# And an index that isn't the signed one is refused, so the above did check it.
cp -r "$apt" "$tmp/tampered"
sed -i 's/^Label: snek$/Label: sneq/' "$tmp/tampered/dists/stable/InRelease"
sed -i "s|copy:$apt |copy:$tmp/tampered |" "$tmp/client-amd64/etc/apt/sources.list"
refuses "$tmp/tampered" client amd64 update

# --- RPM

rpm=$tmp/rpm
mkdir -p "$rpm/packages"
infra/rpm/publish.sh "$tmp/1.2.3-first" "$rpm" >/dev/null
first=$(state "$rpm/packages")
(cd "$rpm" && sha256sum repodata/*.xml.gz >"$tmp/old-rpm")
infra/rpm/publish.sh "$tmp/1.2.4-second" "$rpm" >/dev/null
same "the packages that were there" "$first" "$(state "$rpm/packages" | grep -F -- -1.2.3-)"
(cd "$rpm" && sha256sum --check --quiet "$tmp/old-rpm")

gpg --batch --dearmor --output "$tmp/rpm-keyring.gpg" "$rpm/snek-keyring.gpg"
gpgv --quiet --keyring "$tmp/rpm-keyring.gpg" "$rpm/repodata/repomd.xml.asc" "$rpm/repodata/repomd.xml" 2>"$tmp/log" ||
	fail "repomd.xml.asc: $(cat "$tmp/log")"
# The index of each kind has its hash in its name. Older hash-named files remain available for cached clients.
grep -o 'repodata/[^"]*' "$rpm/repodata/repomd.xml" | while read -r it; do
	[ -f "$rpm/$it" ] || fail "repomd.xml names missing $it"
	hash=${it##*/}
	same "the hash of $it" "${hash%%-*}" "$(sha256sum <"$rpm/$it" | cut -d' ' -f1)"
	grep -qF "<checksum type=\"sha256\">${hash%%-*}</checksum>" "$rpm/repodata/repomd.xml" || fail "repomd.xml has another hash for $it"
done
primary=$(grep -o 'repodata/[^" ]*-primary.xml.gz' "$rpm/repodata/repomd.xml")
same "the packages" "$(cd "$rpm" && sha256sum packages/*.rpm | awk '{ print $1, $2 }' | LC_ALL=C sort)" \
	"$(gzip -dc "$rpm/$primary" |
		sed -n 's|.*<checksum type="sha256" pkgid="YES">\(.*\)</checksum>.*|\1|p; s|.*<location href="\([^"]*\)".*|\1|p' | paste -d' ' - - | LC_ALL=C sort)"
same "how many packages there are" 4 "$(find "$rpm/packages" -name '*.rpm' | wc -l)"
rpmkeys --dbpath "$tmp/rpmkeys" --import "$rpm/snek-keyring.gpg"
check() { rpmkeys --dbpath "$tmp/rpmkeys" --define '_pkgverify_level all' --checksig "$@"; }
check "$rpm"/packages/*.rpm >/dev/null
# It refuses one that isn't signed, so the above did look for signatures.
refuses "NOT OK" check "$tmp/1.2.3-first/snek-1.2.3-1.x86_64.rpm"
same "snek.repo" "[snek]
name=snek
baseurl=https://snek.kixel.me/rpm
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=https://snek.kixel.me/rpm/snek-keyring.gpg" "$(cat "$rpm/snek.repo")"

# --- Both

mkdir "$tmp/empty" "$tmp/foreign"
VERSION=1.2.5 ARCH=386 BINARY_PATH=$tmp/1.2.3-first/snek-x86_64-linux.tar.gz
export VERSION ARCH BINARY_PATH
for it in deb rpm; do nfpm package --config packaging/snek/nfpm.yaml --packager "$it" --target "$tmp/foreign/snek.$it" >/dev/null; done
mkdir "$tmp/foreign-name" "$tmp/bad-version" "$tmp/bad-release"
export ARCH=amd64
sed '/^version:/a version_schema: none' packaging/snek/nfpm.yaml >"$tmp/raw.yaml"
VERSION=1..2 nfpm package --config "$tmp/raw.yaml" --packager deb --target "$tmp/bad-version/snek.deb" >/dev/null
VERSION=1/2 nfpm package --config "$tmp/raw.yaml" --packager rpm --target "$tmp/bad-version/snek.rpm" >/dev/null
echo 'release: "../1"' >>"$tmp/raw.yaml"
nfpm package --config "$tmp/raw.yaml" --packager rpm --target "$tmp/bad-release/snek.rpm" >/dev/null
sed 's/^name: snek$/name: foreign/' packaging/snek/nfpm.yaml >"$tmp/foreign.yaml"
for it in deb rpm; do nfpm package --config "$tmp/foreign.yaml" --packager "$it" --target "$tmp/foreign-name/foreign.$it" >/dev/null; done
both=$(export_keys ours other)
other=$(export_keys other)
for it in apt rpm; do
	publish=infra/$it/publish.sh
	repo=$tmp/$it
	case $it in apt) kind=deb pool=$repo/pool ;; rpm) kind=rpm pool=$repo/packages ;; esac
	before=$(state "$repo")
	refuses "no .$kind in" "$publish" "$tmp/empty" "$repo"
	refuses "is for i" "$publish" "$tmp/foreign" "$repo"
	refuses "'foreign', expected snek" "$publish" "$tmp/foreign-name" "$repo"
	case $it in
	apt) refuses "invalid Version" "$publish" "$tmp/bad-version" "$repo" ;;
	rpm)
		refuses "invalid VERSION" "$publish" "$tmp/bad-version" "$repo"
		refuses "invalid RELEASE" "$publish" "$tmp/bad-release" "$repo"
		;;
	esac
	refuses "is published already, with other" "$publish" "$tmp/1.2.3-changed" "$repo"
	refuses "SIGNING_KEY has to have exactly one secret key" env SIGNING_KEY="$both" "$publish" "$tmp/1.2.4-second" "$repo"
	refuses "SIGNING_KEY" env SIGNING_KEY= "$publish" "$tmp/1.2.4-second" "$repo"
	refuses "SIGNING_PASSWORD" env SIGNING_PASSWORD= "$publish" "$tmp/1.2.4-second" "$repo"
	refuses "Bad passphrase" env SIGNING_PASSWORD=wrong "$publish" "$tmp/1.2.4-second" "$repo"
	refuses "R2_ACCOUNT_ID" env -u R2_ACCOUNT_ID "$publish" "$tmp/1.2.4-second"
	# Clients have the key that is there.
	case $it in
	apt) refuses "immutable" env SIGNING_KEY="$other" "$publish" "$tmp/1.2.4-second" "$repo" ;;
	rpm) refuses "NOT OK" env SIGNING_KEY="$other" "$publish" "$tmp/1.2.4-second" "$repo" ;;
	esac
	same "$it after each of these" "$before" "$(state "$repo")"
	# Again is fine, and changes no package.
	before=$(state "$pool")
	"$publish" "$tmp/1.2.4-second" "$repo" >/dev/null
	same "the packages of $it after the same release" "$before" "$(state "$pool")"
done
echo "both repositories are as they should be"
