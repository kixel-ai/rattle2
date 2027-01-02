#!/bin/sh
# install.test.sh [SHELL...]
#
# Tests site/public/install.sh in each of these shells (`sh` alone by default) with releases that it makes itself. No test uses the
# network: `curl` and `wget` are fakes that read those releases, and `uname` and `sysctl` are fakes that name the host.
set -eu

script=$(cd "$(dirname "$0")/../.." && pwd)/site/public/install.sh
github=https://github.com/kixel-ai/snek/releases

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# The installer has to clean this.
mkdir "$tmp/tmp"

# The only programs that the installer finds, besides the fakes. Each runs with our own PATH, as some hosts have wrappers that need it.
mkdir "$tmp/tools" "$tmp/fake" "$tmp/curl" "$tmp/wget" "$tmp/busybox"
for tool in awk cat chmod cp grep gzip mkdir mktemp mv printf rm sha256sum shasum tar; do
	if command -v "$tool" >/dev/null; then
		printf '#!/bin/sh\nPATH="%s"\nexec %s "$@"\n' "$PATH" "$tool" >"$tmp/tools/$tool"
	fi
done

cat >"$tmp/fake/uname" <<'FAKE'
#!/bin/sh
case $1 in
-s) echo "${HOST%/*}" ;;
-m) echo "${HOST#*/}" ;;
esac
FAKE
cat >"$tmp/fake/sysctl" <<'FAKE'
#!/bin/sh
echo "${ROSETTA:-0}"
FAKE
# These record their arguments, and refuse any that would allow another protocol.
cat >"$tmp/curl/curl" <<'FAKE'
#!/bin/sh
echo "$*" >>"$LOG"
[ "$1 $2 $3 $4 $6" = "--proto =https --tlsv1.2 -fsSL -o" ] || exit 2
cp "$RELEASES/${5#https://github.com/kixel-ai/snek/releases/}" "$7"
FAKE
cat >"$tmp/wget/wget" <<'FAKE'
#!/bin/sh
[ "$1" != --version ] || { echo "GNU Wget ${WGET_VERSION:-1.25.0}" && exit; }
echo "$*" >>"$LOG"
[ "$1 $2 $3 $4 $6" = "--secure-protocol=TLSv1_2 --max-redirect=0 --server-response -q -O" ] || exit 2
case $5 in
*/redirect-http/*) next=http://example.invalid/file ;;
*/redirect-https/* | */redirect-crlf/*) next=https://github.com/kixel-ai/snek/releases/latest/download/${5##*/} ;;
*/loop/*) next=$5 ;;
*/missing/*) echo '  HTTP/1.1 404 Not Found' >&2; exit 8 ;;
*) exec cp "$RELEASES/${5#https://github.com/kixel-ai/snek/releases/}" "$7" ;;
esac
case $5 in
*/redirect-crlf/*) printf '  HTTP/1.1 302 Found\r\n  Location: %s\r\n' "$next" >&2; exit 8 ;;
esac
printf '  HTTP/1.1 302 Found\n  location: %s\n' "$next" >&2
exit 8
FAKE
cat >"$tmp/busybox/wget" <<'FAKE'
#!/bin/sh
echo "wget: unrecognized option: version" >&2
exit 1
FAKE
chmod +x "$tmp"/tools/* "$tmp"/fake/* "$tmp"/curl/* "$tmp"/wget/* "$tmp"/busybox/*

checksums() {
	if command -v sha256sum >/dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi
}

# release FOLDER VERSION: a release of all platforms. Each program knows its own platform.
release() {
	mkdir -p "$tmp/releases/$1" "$tmp/build"
	for platform in x86_64-linux aarch64-linux aarch64-darwin; do
		cat >"$tmp/build/snek" <<PROGRAM
#!/bin/sh
# $platform
case \$* in
--version) echo "snek $2" ;;
"toolchain --can-prove") exit "\${CANNOT_PROVE:-0}" ;;
"init --help") exit "\${NO_INIT:-0}" ;;
*) exit 2 ;;
esac
PROGRAM
		# The installer sets the mode, whatever the archive has.
		chmod 0700 "$tmp/build/snek"
		echo license >"$tmp/build/COPYRIGHT"
		tar -czf "$tmp/releases/$1/snek-$platform.tar.gz" -C "$tmp/build" snek COPYRIGHT
	done
	(cd "$tmp/releases/$1" && checksums snek-*.tar.gz >SHA256SUMS)
}
release latest/download 1.2.0
release download/snek-v1.1.0 1.1.0
# Each of the others is broken in one way.
copy() {
	mkdir -p "$tmp/releases/$1"
	cp "$tmp"/releases/latest/download/* "$tmp/releases/$1"
}
copy corrupt
echo more >>"$tmp/releases/corrupt/snek-x86_64-linux.tar.gz"
copy unlisted
sed '/x86_64-linux/d' "$tmp/releases/latest/download/SHA256SUMS" >"$tmp/releases/unlisted/SHA256SUMS"
copy twice
cat "$tmp/releases/corrupt/SHA256SUMS" >>"$tmp/releases/twice/SHA256SUMS"
copy sumless
rm "$tmp/releases/sumless/SHA256SUMS"
copy hollow
tar -czf "$tmp/releases/hollow/snek-x86_64-linux.tar.gz" -C "$tmp/build" COPYRIGHT
(cd "$tmp/releases/hollow" && checksums snek-*.tar.gz >SHA256SUMS)
copy broken
printf '#!/bin/sh\nexit 1\n' >"$tmp/build/snek"
tar -czf "$tmp/releases/broken/snek-x86_64-linux.tar.gz" -C "$tmp/build" snek
(cd "$tmp/releases/broken" && checksums snek-*.tar.gz >SHA256SUMS)

failures=0
fail() {
	echo "FAIL [$shell] $name: $*" >&2
	sed 's/^/  | /' "$tmp/out" >&2
	failures=$((failures + 1))
}

# start NAME: a test with an empty home, on x86-64 Linux with curl.
start() {
	name=$1
	rm -rf "${tmp:?}/home"
	mkdir "$tmp/home"
	: >"$tmp/log"
	: >"$tmp/out"
	path=$tmp/fake:$tmp/curl:$tmp/tools
	dest=$tmp/home/.local/bin/snek
}

# run VARIABLES [ARGUMENT...]: the installer, as `curl | sh` runs it, with these VARIABLE=VALUE words in an environment without others.
run() {
	variables=$1
	shift
	# shellcheck disable=SC2086 # Each is a word of its own, and none has spaces.
	env -i PATH="$path" HOME="$tmp/home" TMPDIR="$tmp/tmp" LOG="$tmp/log" RELEASES="$tmp/releases" HOST=Linux/x86_64 $variables \
		"$shell" -s -- "$@" <"$script" >"$tmp/out" 2>&1
}

# ok VARIABLES [ARGUMENT...]: it succeeds, and leaves nothing but the program.
ok() {
	run "$@" || fail "exited with $?"
	clean
}

# refuse PATTERN VARIABLES [ARGUMENT...]: it fails and says so, and doesn't touch what is installed.
refuse() {
	pattern=$1
	shift
	mkdir -p "${dest%/*}"
	echo old >"$dest"
	if run "$@"; then fail "succeeded"; fi
	says "$pattern"
	[ "$(cat "$dest")" = old ] || fail "replaced the old program"
	clean
}

clean() {
	[ -z "$(ls -A "$tmp/tmp")" ] || fail "left files in TMPDIR"
	for left in "${dest%/*}"/.snek.*; do
		[ ! -e "$left" ] || fail "left $left"
	done
}

says() {
	grep -qF -- "$1" "$tmp/out" || fail "does not say: $1"
}

silent() {
	if grep -qF -- "$1" "$tmp/out"; then fail "says: $1"; fi
}

fetched() {
	grep -qF -- "$1" "$tmp/log" || fail "did not fetch $1, but: $(cat "$tmp/log")"
}

# installed VERSION PLATFORM
installed() {
	[ "$("$dest" --version)" = "snek $1" ] || fail "$dest is not snek $1"
	grep -qx "# $2" "$dest" || fail "$dest is not for $2"
	case $(ls -l "$dest") in -rwxr-xr-x*) ;; *) fail "the mode is not 0755" ;; esac
}

suite() {
	start "the latest"
	ok ""
	installed 1.2.0 x86_64-linux
	fetched "$github/latest/download/SHA256SUMS"
	fetched "$github/latest/download/snek-x86_64-linux.tar.gz"
	says "installed snek 1.2.0 to $dest"
	says "this host can prove"
	says "add $tmp/home/.local/bin to PATH"
	says "snek toolchain"
	says "snek init"

	start "an upgrade, on PATH, without init or proofs"
	mkdir -p "${dest%/*}"
	echo old >"$dest"
	chmod +x "$dest"
	path=$path:${dest%/*}
	ok "CANNOT_PROVE=1 NO_INIT=2"
	installed 1.2.0 x86_64-linux
	says "this host cannot prove"
	silent "to PATH"
	silent "warning"
	silent "snek init"

	start "a release without --can-prove"
	ok "CANNOT_PROVE=2"
	silent "prove"

	start "another snek first on PATH"
	mkdir -p "$tmp/home/other" "${dest%/*}"
	printf '#!/bin/sh\n' >"$tmp/home/other/snek"
	chmod +x "$tmp/home/other/snek"
	path=$path:$tmp/home/other:${dest%/*}
	ok ""
	says "warning: $tmp/home/other/snek comes first"

	for it in Linux/aarch64=aarch64-linux Linux/arm64=aarch64-linux Darwin/arm64=aarch64-darwin; do
		start "${it%=*}"
		ok "HOST=${it%=*}"
		installed 1.2.0 "${it#*=}"
	done
	start "Rosetta"
	ok "HOST=Darwin/x86_64 ROSETTA=1"
	installed 1.2.0 aarch64-darwin
	for it in Darwin/x86_64 Linux/i686 Linux/armv7l FreeBSD/amd64; do
		start "$it"
		refuse "nix profile add github:kixel-ai/snek#snek" "HOST=$it"
		says "build from source"
		[ ! -s "$tmp/log" ] || fail "fetched something"
	done

	start "--version"
	ok "" --version 1.1.0
	installed 1.1.0 x86_64-linux
	fetched "$github/download/snek-v1.1.0/snek-x86_64-linux.tar.gz"
	start "SNEK_VERSION"
	ok "SNEK_VERSION=1.1.0"
	installed 1.1.0 x86_64-linux
	start "--version over SNEK_VERSION"
	ok "SNEK_VERSION=1.1.0" --version latest
	installed 1.2.0 x86_64-linux
	start "a version that is not released"
	refuse "cannot download $github/download/snek-v9.9.9/SHA256SUMS" "" --version 9.9.9
	for it in v1.1.0 1.1 1.1.0-rc1 ../1.1.0 "1.1.0
1.1.0"; do
		start "version $it"
		refuse "invalid version" "" --version "$it"
	done

	start "--dir"
	dest="$tmp/home/a folder/bin/snek"
	ok "" --dir "$tmp/home/a folder/bin"
	installed 1.2.0 x86_64-linux
	start "SNEK_INSTALL_DIR"
	dest=$tmp/home/bin/snek
	ok "SNEK_INSTALL_DIR=$tmp/home/bin"
	installed 1.2.0 x86_64-linux
	start "a symlink"
	mkdir -p "${dest%/*}"
	ln -s /nowhere "$dest"
	if run ""; then fail "succeeded"; fi
	says "is a symlink"

	start "a corrupt archive"
	refuse "checksum mismatch" "SNEK_DOWNLOAD_URL=file://$tmp/releases/corrupt"
	start "an archive without a checksum"
	refuse "no checksum for snek-x86_64-linux.tar.gz" "SNEK_DOWNLOAD_URL=file://$tmp/releases/unlisted"
	start "an archive with two checksums"
	refuse "checksum mismatch" "SNEK_DOWNLOAD_URL=file://$tmp/releases/twice"
	start "no SHA256SUMS"
	refuse "cannot download" "SNEK_DOWNLOAD_URL=file://$tmp/releases/sumless"
	start "an archive without snek"
	refuse "cannot extract snek" "SNEK_DOWNLOAD_URL=file://$tmp/releases/hollow"
	start "a program that does not run"
	refuse "does not run on this host" "SNEK_DOWNLOAD_URL=file://$tmp/releases/broken"

	start "SNEK_DOWNLOAD_URL"
	path=$tmp/fake:$tmp/tools
	ok "SNEK_DOWNLOAD_URL=file://$tmp/releases/download/snek-v1.1.0"
	installed 1.1.0 x86_64-linux
	start "SNEK_DOWNLOAD_URL with another version"
	refuse "asked for snek 1.2.0" "SNEK_DOWNLOAD_URL=file://$tmp/releases/download/snek-v1.1.0" --version 1.2.0
	start "SNEK_DOWNLOAD_URL over http"
	refuse "must start with https://" "SNEK_DOWNLOAD_URL=http://example.com"

	start "wget"
	path=$tmp/fake:$tmp/wget:$tmp/tools
	ok ""
	installed 1.2.0 x86_64-linux
	start "wget follows HTTPS redirects and strips a trailing slash"
	path=$tmp/fake:$tmp/wget:$tmp/tools
	ok "SNEK_DOWNLOAD_URL=$github/redirect-https///"
	fetched "$github/redirect-https/SHA256SUMS"
	fetched "$github/latest/download/snek-x86_64-linux.tar.gz"
	installed 1.2.0 x86_64-linux
	start "wget follows HTTPS redirects with CRLF headers"
	path=$tmp/fake:$tmp/wget:$tmp/tools
	ok "SNEK_DOWNLOAD_URL=$github/redirect-crlf"
	installed 1.2.0 x86_64-linux
	start "wget refuses HTTP redirects"
	path=$tmp/fake:$tmp/wget:$tmp/tools
	refuse "refused non-HTTPS redirect" "SNEK_DOWNLOAD_URL=https://github.com/kixel-ai/snek/releases/redirect-http"
	[ "$(wc -l <"$tmp/log")" -eq 1 ] || fail "followed the downgrade"
	start "wget redirect loop"
	path=$tmp/fake:$tmp/wget:$tmp/tools
	refuse "too many redirects" "SNEK_DOWNLOAD_URL=$github/loop"
	start "wget download error"
	path=$tmp/fake:$tmp/wget:$tmp/tools
	refuse "cannot download" "SNEK_DOWNLOAD_URL=$github/missing"
	start "Wget2 does not report a redirect failure"
	path=$tmp/fake:$tmp/wget:$tmp/tools
	refuse "curl or GNU wget 1.x is required" "WGET_VERSION=2.2.1"
	start "BusyBox's wget"
	path=$tmp/fake:$tmp/busybox:$tmp/tools
	refuse "curl or GNU wget 1.x is required" ""
	start "no curl or wget"
	path=$tmp/fake:$tmp/tools
	refuse "curl or GNU wget 1.x is required" ""

	start "--help"
	ok "" --help
	says "Usage:"
	[ ! -e "$dest" ] || fail "installed something"
	start "an unknown option"
	refuse "unknown option '--nope'" "" --nope
	start "an option without its value"
	refuse "--dir needs a value" "" --dir

	start "a download that is cut off"
	sed '$d' "$script" >"$tmp/cut"
	env -i PATH="$path" "$shell" <"$tmp/cut" >"$tmp/out" 2>&1 || fail "exited with $?"
	[ ! -s "$tmp/out" ] || fail "did something"
}

[ $# -gt 0 ] || set -- sh
for shell in "$@"; do
	shell=$(command -v "$shell")
	suite
done
[ "$failures" = 0 ] || { echo "$failures failures" >&2 && exit 1; }
echo "install.sh passes in $*"
