#!/usr/bin/env bash
# publish.sh PACKAGES [DEST]
#
# Signs each .rpm in the folder PACKAGES, adds it to the RPM repository in DEST, which is the bucket of https://snek.kixel.me/rpm by
# default, and signs its new index. Packages that DEST has stay, and none is ever replaced. rpm-repo.yml runs this in
# `nix develop .#repos`.
#
# DEST has:
#   snek-keyring.gpg              the public key, ASCII-armored, as `rpm` wants it
#   snek.repo                     for /etc/yum.repos.d
#   repodata/repomd.xml{,.asc}    the signed hashes of the next
#   repodata/HASH-*.xml.gz        the index
#   packages/snek-VERSION-1.{x86_64,aarch64}.rpm
#
# It needs SIGNING_KEY, an ASCII-armored secret key, its SIGNING_PASSWORD, and for a bucket R2_ACCOUNT_ID, R2_ACCESS_KEY_ID and
# R2_SECRET_ACCESS_KEY.
#
# The Worker lets clients keep the public key for a year, so another key is refused as well. A new one needs another name here and in
# the rules of site/src/worker.ts. The packages that are there keep the signature of the old one, so the check below has to import both,
# and `gpgkey` in snek.repo has to name both.
set -euo pipefail

packages=$(cd "$1" && pwd)
dest=${2:-r2:snek-rpm}
# shellcheck source=infra/lib.sh
. "$(dirname "$0")/../lib.sh"

shopt -s nullglob
rpms=("$packages"/*.rpm)
[ ${#rpms[@]} != 0 ] || die "no .rpm in $packages"
use_r2 "$dest"
import_key

# field RPM TAG: with a database of our own, as this host may have none.
field() { rpm --dbpath "$work/rpmdb" --nosignature --query --package --queryformat "%{$2}" "$1"; }

repo=$work/repo
mkdir -p "$repo/packages"
rclone copy "$dest/packages" "$repo/packages"
for rpm in "${rpms[@]}"; do
	name=$(field "$rpm" NAME)
	version=$(field "$rpm" VERSION)
	release=$(field "$rpm" RELEASE)
	[ "$name" = snek ] || die "$rpm has NAME '$name', expected snek"
	version_field "$rpm" VERSION "$version"
	version_field "$rpm" RELEASE "$release"
	arch=$(field "$rpm" ARCH)
	case $arch in x86_64 | aarch64) ;; *) die "$rpm is for $arch, and not for x86_64 or aarch64" ;; esac
	to=$repo/packages/$name-$version-$release.$arch.rpm
	# The hash of the header, which has that of the files. A signature changes neither.
	hash=$(field "$rpm" SHA256HEADER)
	[[ $hash =~ ^[0-9a-f]{64}$ ]] || die "$rpm has no SHA-256 of its header"
	if [ -e "$to" ]; then
		[ "$hash" = "$(field "$to" SHA256HEADER)" ] || die "${to##*/} is published already, with other contents"
	else
		cp "$rpm" "$to"
		rpmsign --addsign --define "_gpg_name $key" \
			--define "_gpg_sign_cmd_extra_args --batch --pinentry-mode loopback --passphrase-file \"$GNUPGHOME/passphrase\"" "$to"
	fi
done

mkdir "$work/public"
gpg --batch --armor --export "$key" >"$work/public/snek-keyring.gpg"
cat >"$work/snek.repo" <<'REPO'
[snek]
name=snek
baseurl=https://snek.kixel.me/rpm
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=https://snek.kixel.me/rpm/snek-keyring.gpg
REPO

# As `dnf` will. It refuses a package without a signature, or with that of another key.
rpmkeys --dbpath "$work/keys" --import "$work/public/snek-keyring.gpg"
rpmkeys --dbpath "$work/keys" --define '_pkgverify_level all' --checksig "$repo"/packages/*.rpm

# With gzip, which every `dnf` and `zypper` reads.
createrepo_c --quiet --general-compress-type=gz "$repo"
sign --armor --detach-sign --output "$repo/repodata/repomd.xml.asc" "$repo/repodata/repomd.xml"

add "$work/public" "$dest"
add "$repo/packages" "$dest/packages"
add "$repo/repodata" "$dest/repodata" --exclude 'repomd.xml*'
rclone copy --checksum --include 'repomd.xml*' "$repo/repodata" "$dest/repodata"
rclone copyto --checksum "$work/snek.repo" "$dest/snek.repo"
echo "published ${rpms[*]##*/} to $dest"
