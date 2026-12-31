#!/usr/bin/env bash
# publish.sh PACKAGES [DEST]
#
# Adds each .deb in the folder PACKAGES to the APT repository in DEST, which is the bucket of https://snek.kixel.me/apt by default, and
# signs its new index. Packages that DEST has stay, and none is ever replaced. apt-repo.yml runs this in `nix develop .#repos`.
#
# DEST has:
#   snek-keyring.gpg                                      the public key
#   dists/stable/{InRelease,Release,Release.gpg}          the signed hashes of the next
#   dists/stable/main/binary-{amd64,arm64}/Packages{,.gz} the index
#   dists/stable/main/binary-*/by-hash/SHA{256,512}/HASH immutable copies
#   pool/main/s/snek/snek_VERSION_ARCH.deb
#
# It needs SIGNING_KEY, an ASCII-armored secret key, its SIGNING_PASSWORD, and for a bucket R2_ACCOUNT_ID, R2_ACCESS_KEY_ID and
# R2_SECRET_ACCESS_KEY.
#
# The Worker lets clients keep the public key for a year, so another key is refused as well. A new one needs another name here and in
# the rules of site/src/worker.ts, and each user has to get it.
set -euo pipefail

packages=$(cd "$1" && pwd)
dest=${2:-r2:snek-apt}
# shellcheck source=infra/lib.sh
. "$(dirname "$0")/../lib.sh"

shopt -s nullglob
debs=("$packages"/*.deb)
[ ${#debs[@]} != 0 ] || die "no .deb in $packages"
use_r2 "$dest"
import_key

repo=$work/repo
mkdir -p "$repo/pool"
rclone copy "$dest/pool" "$repo/pool"
for deb in "${debs[@]}"; do
	name=$(dpkg-deb --field "$deb" Package)
	version=$(dpkg-deb --field "$deb" Version)
	arch=$(dpkg-deb --field "$deb" Architecture)
	[ "$name" = snek ] || die "$deb has Package '$name', expected snek"
	version_field "$deb" Version "$version"
	case $arch in amd64 | arm64) ;; *) die "$deb is for $arch, and not for amd64 or arm64" ;; esac
	# Its name has no epoch, as is usual.
	to=$repo/pool/main/s/snek/snek_${version#*:}_$arch.deb
	if [ -e "$to" ]; then
		cmp "$deb" "$to" || die "${to##*/} is published already, with other bytes"
	else
		mkdir -p "${to%/*}"
		cp "$deb" "$to"
	fi
done

cd "$repo"
for arch in amd64 arm64; do
	index=dists/stable/main/binary-$arch
	mkdir -p "$index"
	apt-ftparchive --arch "$arch" packages pool/main >"$index/Packages"
	gzip -9kn "$index/Packages"
	# APT prefers the strongest digest advertised in Release.
	for algo in SHA256 SHA512; do
		dir=$work/hashes/$index/by-hash/$algo
		mkdir -p "$dir"
		for file in "$index/Packages" "$index/Packages.gz"; do
			hash=$("${algo,,}sum" <"$file")
			ln "$file" "$dir/${hash%% *}"
		done
	done
done
apt-ftparchive \
	-o APT::FTPArchive::Release::Acquire-By-Hash=yes \
	-o APT::FTPArchive::Release::Origin=kixel-ai \
	-o APT::FTPArchive::Release::Label=snek \
	-o APT::FTPArchive::Release::Suite=stable \
	-o APT::FTPArchive::Release::Codename=stable \
	-o APT::FTPArchive::Release::Architectures="amd64 arm64" \
	-o APT::FTPArchive::Release::Components=main \
	release dists/stable >"$work/Release"
sign --armor --detach-sign --output "$work/Release.gpg" "$work/Release"
sign --clearsign --output "$work/InRelease" "$work/Release"

mkdir "$work/public"
gpg --batch --export "$key" >"$work/public/snek-keyring.gpg"
add "$work/public" "$dest"
add pool "$dest/pool"
add "$work/hashes" "$dest"
rclone copy --checksum dists "$dest/dists"
# Switch the self-contained InRelease last.
for file in Release Release.gpg InRelease; do
	rclone copyto --checksum "$work/$file" "$dest/dists/stable/$file"
done
echo "published ${debs[*]##*/} to $dest"
