#!/bin/sh
# Install or upgrade snek from its GitHub release:
#
#   curl -fsSL https://snek.kixel.me/install.sh | sh
#   curl -fsSL https://snek.kixel.me/install.sh | sh -s -- --version 0.2.0 --dir ~/bin
#
# Everything runs from the last line, so a download that is cut off runs nothing.
set -eu

repository=https://github.com/kixel-ai/snek

usage() {
	cat <<USAGE
Install or upgrade snek.

Usage: install.sh [--version X.Y.Z] [--dir DIR]

  --version X.Y.Z  the release to install (default: \$SNEK_VERSION, or the latest)
  --dir DIR        where to put it (default: \$SNEK_INSTALL_DIR, or ~/.local/bin)
  -h, --help       show this help

\$SNEK_DOWNLOAD_URL replaces the folder with the archives and SHA256SUMS. It is an https:// or file:// URL.
USAGE
}

say() {
	printf 'snek: %s\n' "$*"
}

die() {
	printf 'snek: error: %s\n' "$*" >&2
	exit 1
}

has() {
	command -v "$1" >/dev/null 2>&1
}

# Sets $platform to the name that the release has for this host.
detect() {
	os=$(uname -s)
	arch=$(uname -m)
	# A shell under Rosetta reports x86_64 on Apple silicon.
	if [ "$os/$arch" = Darwin/x86_64 ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null || true)" = 1 ]; then
		arch=arm64
	fi
	case $os/$arch in
	Darwin/arm64) platform=aarch64-darwin ;;
	Linux/x86_64) platform=x86_64-linux ;;
	Linux/aarch64 | Linux/arm64) platform=aarch64-linux ;;
	*) die "no release for $os on $arch. Use Nix (nix profile add github:kixel-ai/snek#snek) or build from source: $repository" ;;
	esac
}

# BusyBox wget may skip certificate checks. Wget2 reports success at the redirect limit without headers.
choose_fetcher() {
	case $base in
	file://*) fetcher=copy ;;
	https://*)
		if has curl; then
			fetcher=curl
		elif has wget && wget --version 2>/dev/null | grep -q '^GNU Wget 1\.'; then
			fetcher=wget
		else
			die "curl or GNU wget 1.x is required"
		fi
		;;
	*) die "SNEK_DOWNLOAD_URL must start with https:// or file://, not '$base'" ;;
	esac
}

# fetch NAME: downloads it to $work.
fetch() {
	case $fetcher in
	copy) cp "${base#file://}/$1" "$work/$1" ;;
	curl) curl --proto '=https' --tlsv1.2 -fsSL "$base/$1" -o "$work/$1" ;;
	wget)
		url=$base/$1
		headers=$work/headers
		redirects=0
		while :; do
			if wget --secure-protocol=TLSv1_2 --max-redirect=0 --server-response -q "$url" -O "$work/$1" 2>"$headers"; then
				break
			fi
			# Only a redirect response with a single Location can start another request.
			next=$(awk '
				$1 ~ /^HTTP\// { status = $2; count = 0 }
				tolower($1) == "location:" { count++; location = $2; sub(/\r$/, "", location) }
				END { if (status ~ /^30[12378]$/ && count == 1) print location }
			' "$headers") || die "cannot read wget response"
			case $next in
			"") die "cannot download $url" ;;
			https://*) url=$next ;;
			*) die "refused non-HTTPS redirect downloading $url" ;;
			esac
			# Match Invoke-WebRequest's default limit.
			redirects=$((redirects + 1))
			[ "$redirects" -le 5 ] || die "too many redirects downloading $base/$1"
		done
		;;
	esac || die "cannot download $base/$1"
}

main() {
	version=${SNEK_VERSION:-latest}
	dir=${SNEK_INSTALL_DIR:-}
	while [ $# -gt 0 ]; do
		case $1 in
		--version)
			[ -n "${2:-}" ] || die "--version needs a value"
			version=$2
			shift 2
			;;
		--dir)
			[ -n "${2:-}" ] || die "--dir needs a value"
			dir=$2
			shift 2
			;;
		-h | --help)
			usage
			return
			;;
		*) die "unknown option '$1'; see --help" ;;
		esac
	done
	if [ -z "$dir" ]; then
		[ -n "${HOME:-}" ] || die "HOME is not set; pass --dir"
		dir=$HOME/.local/bin
	fi

	if [ "$version" = latest ]; then
		base=$repository/releases/latest/download
	else
		# `grep` checks each line, and no version has two.
		case $version in *[!0-9.]*) die "invalid version '$version'; expected X.Y.Z, such as 0.2.0" ;; esac
		printf '%s\n' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' ||
			die "invalid version '$version'; expected X.Y.Z, such as 0.2.0"
		base=$repository/releases/download/snek-v$version
	fi
	base=${SNEK_DOWNLOAD_URL:-$base}
	while [ "${base%/}" != "$base" ]; do base=${base%/}; done

	detect
	choose_fetcher
	has tar || die "tar is required"
	if has sha256sum; then
		sum=sha256sum
	elif has shasum; then
		sum="shasum -a 256"
	else
		die "sha256sum or shasum is required to verify the download"
	fi

	mkdir -p -- "$dir" || die "cannot create $dir"
	dir=$(CDPATH='' cd -- "$dir" && pwd) || die "cannot open $dir"
	dest=$dir/snek
	[ ! -L "$dest" ] || die "$dest is a symlink, probably of a package manager; upgrade it there or pass --dir"
	[ ! -e "$dest" ] || [ -f "$dest" ] || die "$dest exists and is not a file"

	work=
	staged=
	trap '[ -z "$work" ] || rm -rf "$work"; [ -z "$staged" ] || rm -f "$staged"' EXIT
	trap 'exit 129' HUP
	trap 'exit 130' INT
	trap 'exit 143' TERM
	work=$(mktemp -d)

	archive=snek-$platform.tar.gz
	say "downloading $base/$archive"
	fetch SHA256SUMS
	fetch "$archive"
	expected=$(awk -v name="$archive" '$2 == name { print $1 }' "$work/SHA256SUMS")
	[ -n "$expected" ] || die "SHA256SUMS has no checksum for $archive; not installing it"
	# $sum is a command and its arguments.
	actual=$($sum "$work/$archive")
	actual=${actual%% *}
	[ "$actual" = "$expected" ] || die "checksum mismatch for $archive; not installing it"

	tar -xzf "$work/$archive" -C "$work" snek || die "cannot extract snek from $archive"
	[ -f "$work/snek" ] && [ ! -L "$work/snek" ] || die "$archive has no executable named snek"

	# Beside its destination, so that one rename replaces the old one, and only once the new one runs.
	staged=$(mktemp "$dir/.snek.XXXXXX") || die "cannot write to $dir"
	cp "$work/snek" "$staged" || die "cannot write to $dir"
	chmod 0755 "$staged"
	installed=$("$staged" --version) || die "$archive does not run on this host; not installing it"
	[ "$version" = latest ] || [ "$installed" = "snek $version" ] ||
		die "asked for snek $version, but $base has $installed; not installing it"
	mv -f "$staged" "$dest" || die "cannot replace $dest"
	staged=

	say "installed $installed to $dest"
	# Releases before 0.2.0 don't have the option, and exit with 2.
	can_prove=0
	"$dest" toolchain --can-prove >/dev/null 2>&1 || can_prove=$?
	case $can_prove in
	0) say "this host can prove" ;;
	1) say "this host cannot prove, but can use what is proven elsewhere" ;;
	esac
	found=$(command -v snek || true)
	if [ "$found" != "$dest" ]; then
		case :${PATH:-}: in
		*:"$dir":*) say "warning: $found comes first on PATH, and runs instead" ;;
		*) say "add $dir to PATH, for example: export PATH=\"$dir:\$PATH\"" ;;
		esac
	fi
	say "next, get the Rattle toolchain: snek toolchain"
	# Releases before `snek init` install with this script too.
	if "$dest" init --help >/dev/null 2>&1; then
		say "or start a project: snek init"
	fi
}

main "$@"
