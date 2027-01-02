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

# --- brew.sh and winget.sh (offline positive and negative controls)

brew_release=$work/brew-release
mkdir "$brew_release"
for platform in x86_64-linux aarch64-linux aarch64-darwin; do
	tar -czf "$brew_release/snek-$platform.tar.gz" -C "$work/$platform" snek -C "$PWD" COPYRIGHT LICENSE-APACHE LICENSE-MIT
done
printf 'fake windows zip payload\n' >"$brew_release/snek-x86_64-windows.zip"
(
	cd "$brew_release"
	sha256sum snek-x86_64-linux.tar.gz snek-aarch64-linux.tar.gz snek-aarch64-darwin.tar.gz snek-x86_64-windows.zip >SHA256SUMS
)

# Positive render + ruby -c + read-brew.rb cross-check against SHA256SUMS.
packaging/brew.sh render snek-v1.2.3 "$brew_release" "$work/rendered.rb"
ruby -c "$work/rendered.rb" >/dev/null
same "brew.sh render matches render-brew.py" "$(cat "$work/snek.rb")" "$(cat "$work/rendered.rb")"

# Malformed tag negative controls for both brew.sh and winget.sh.
for bad_tag in "" "v1.2.3" "1.2.3" "snek-v1.2" "snek-v1.2.3-rc1" "snek-v1.2.3;id" "../snek-v1.2.3" $'snek-v1.2.3\nextra=1'; do
	refuses "isn't a tag" packaging/brew.sh parse-tag "$bad_tag"
	refuses "isn't a tag" packaging/brew.sh render "$bad_tag" "$brew_release" "$work/bad.rb"
	refuses "isn't a tag" packaging/winget.sh parse-tag "$bad_tag"
done
same "brew.sh parse-tag" "1.2.3" "$(packaging/brew.sh parse-tag snek-v1.2.3)"
same "winget.sh parse-tag" "1.2.3" "$(packaging/winget.sh parse-tag snek-v1.2.3)"

# Wrong hash, missing entry, duplicate entry, missing asset, missing SHA256SUMS.
cp -r "$brew_release" "$work/bad-hash"
sed -i 's/^[0-9a-f]\{64\}  snek-aarch64-darwin\.tar\.gz$/0000000000000000000000000000000000000000000000000000000000000000  snek-aarch64-darwin.tar.gz/' "$work/bad-hash/SHA256SUMS"
refuses "sha256 mismatch for snek-aarch64-darwin.tar.gz" packaging/brew.sh render snek-v1.2.3 "$work/bad-hash" "$work/bad.rb"

cp -r "$brew_release" "$work/missing-sum"
grep -v 'snek-x86_64-linux.tar.gz' "$brew_release/SHA256SUMS" >"$work/missing-sum/SHA256SUMS"
refuses "SHA256SUMS has no entry for snek-x86_64-linux.tar.gz" packaging/brew.sh render snek-v1.2.3 "$work/missing-sum" "$work/bad.rb"

cp -r "$brew_release" "$work/dup-sum"
grep 'snek-aarch64-linux.tar.gz' "$brew_release/SHA256SUMS" >>"$work/dup-sum/SHA256SUMS"
refuses "SHA256SUMS has duplicate entries for snek-aarch64-linux.tar.gz" packaging/brew.sh render snek-v1.2.3 "$work/dup-sum" "$work/bad.rb"

cp -r "$brew_release" "$work/missing-asset"
rm "$work/missing-asset/snek-aarch64-linux.tar.gz"
refuses "missing release asset" packaging/brew.sh render snek-v1.2.3 "$work/missing-asset" "$work/bad.rb"

cp -r "$brew_release" "$work/no-sums"
rm "$work/no-sums/SHA256SUMS"
refuses "missing $work/no-sums/SHA256SUMS" packaging/brew.sh render snek-v1.2.3 "$work/no-sums" "$work/bad.rb"

# brew.sh stage: seeds README.md when absent, commits bump, is idempotent, preserves existing README.md.
tap=$work/tap
git init -q -b main "$tap"
packaging/brew.sh stage snek-v1.2.3 "$work/rendered.rb" "$tap" >/dev/null
[ -f "$tap/README.md" ] || fail "stage did not seed README.md"
cmp "$work/rendered.rb" "$tap/Formula/snek.rb"
same "first tap commit subject" "snek: bump to v1.2.3" "$(git -C "$tap" log -1 --format=%s)"
head1=$(git -C "$tap" rev-parse HEAD)
# Re-staging the same formula is a clean no-op.
packaging/brew.sh stage snek-v1.2.3 "$work/rendered.rb" "$tap" >/dev/null
same "idempotent tap head" "$head1" "$(git -C "$tap" rev-parse HEAD)"
# Mismatched tag vs formula is refused.
refuses "does not reference snek-v1.2.4/" packaging/brew.sh stage snek-v1.2.4 "$work/rendered.rb" "$tap"
# Existing README.md is preserved on a real bump.
printf 'custom readme\n' >"$tap/README.md"
git -C "$tap" add README.md
GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.invalid GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.invalid \
	git -C "$tap" commit -q -m "custom readme"
packaging/brew.sh render snek-v1.2.4 "$brew_release" "$work/rendered-124.rb"
packaging/brew.sh stage snek-v1.2.4 "$work/rendered-124.rb" "$tap" >/dev/null
same "second tap commit subject" "snek: bump to v1.2.4" "$(git -C "$tap" log -1 --format=%s)"
same "existing tap README preserved" "custom readme" "$(cat "$tap/README.md")"
# Downgrading to an older version is refused.
refuses "refusing to downgrade Formula/snek.rb from v1.2.4 to v1.2.3" packaging/brew.sh stage snek-v1.2.3 "$work/rendered.rb" "$tap"

# winget.sh asset regex and SHA256SUMS checks.
same "winget match-assets" "snek-x86_64-windows.zip" "$(
	printf '%s\n' SHA256SUMS snek-aarch64-darwin.tar.gz snek-x86_64-windows.zip snek_1.2.3_amd64.deb |
		packaging/winget.sh match-assets
)"
refuses "no asset matches" bash -c 'printf "%s\n" SHA256SUMS snek-x86_64-linux.tar.gz | packaging/winget.sh match-assets'
refuses "no asset matches" bash -c 'printf "%s\n" prefix-snek-x86_64-windows.zip | packaging/winget.sh match-assets'
packaging/winget.sh verify-checksum "$brew_release"
cp -r "$brew_release" "$work/bad-win-hash"
sed -i 's/^[0-9a-f]\{64\}  snek-x86_64-windows\.zip$/0000000000000000000000000000000000000000000000000000000000000000  snek-x86_64-windows.zip/' "$work/bad-win-hash/SHA256SUMS"
refuses "sha256 mismatch for snek-x86_64-windows.zip" packaging/winget.sh verify-checksum "$work/bad-win-hash"
cp -r "$brew_release" "$work/missing-win"
rm "$work/missing-win/snek-x86_64-windows.zip"
refuses "missing release asset" packaging/winget.sh verify-checksum "$work/missing-win"

# Offline credential check & sync tests using a fake `gh` in PATH.
fakebin=$work/fakebin
mkdir "$fakebin"
cat >"$fakebin/gh" <<'FAKEGH'
#!/usr/bin/env bash
set -euo pipefail
if [ "${FAKE_GH_LOG:-}" != "" ]; then
	echo "$*" >>"$FAKE_GH_LOG"
fi
if [ "$1" = api ]; then
	shift
	method=GET
	include=0
	endpoint=""
	while [ $# -gt 0 ]; do
		case "$1" in
		--method) method=$2; shift 2 ;;
		--include) include=1; shift ;;
		--jq | -f) shift 2 ;;
		*) endpoint=$1; shift ;;
		esac
	done
	case "$method $endpoint" in
	"GET installation/repositories")
		[ "${FAKE_INSTALL_FAIL:-0}" = 0 ] || exit 1
		printf '%s|%s\n' "${FAKE_TOTAL:-1}" "${FAKE_REPOS-kixel-ai/homebrew-tap}"
		;;
	"GET repos/kixel-ai/homebrew-tap/branches/main")
		[ "${FAKE_BRANCH_FAIL:-0}" = 0 ] || exit 1
		printf '%s\n' "${FAKE_BRANCH:-main}"
		;;
	"GET user")
		[ "${FAKE_USER_FAIL:-0}" = 0 ] || exit 1
		if [ "$include" = 1 ]; then
			printf 'HTTP/2.0 200 OK\r\nX-OAuth-Scopes: %s\r\n\r\n%s\n' "${FAKE_SCOPES:-public_repo, workflow}" "${FAKE_USER:-kixelated}"
		else
			printf '%s\n' "${FAKE_USER:-kixelated}"
		fi
		;;
	"GET repos/kixelated/winget-pkgs")
		[ "${FAKE_FORK_FAIL:-0}" = 0 ] || exit 1
		printf '%s|%s|%s|%s\n' "${FAKE_IS_FORK:-true}" "${FAKE_PARENT-microsoft/winget-pkgs}" "${FAKE_DEFAULT_BRANCH:-master}" "${FAKE_FORK_PUSH:-true}"
		;;
	"GET repos/microsoft/winget-pkgs/compare/master...kixelated:winget-pkgs:master")
		[ "${FAKE_COMPARE_FAIL:-0}" = 0 ] || exit 1
		printf '%s %s\n' "${FAKE_AHEAD:-0}" "${FAKE_BEHIND:-5}"
		;;
	"POST repos/kixelated/winget-pkgs/merge-upstream")
		[ "${FAKE_MERGE_FAIL:-0}" = 0 ] || exit 1
		printf '%s\n' "${FAKE_MERGE_TYPE:-fast-forward}"
		;;
	*)
		echo "unexpected gh api call: $method $endpoint" >&2
		exit 1
		;;
	esac
else
	echo "unexpected gh call: $*" >&2
	exit 1
fi
FAKEGH
chmod +x "$fakebin/gh"

# brew.sh check-credentials positive + negative controls.
PATH="$fakebin:$PATH" GH_TOKEN=fake-app-token packaging/brew.sh check-credentials >/dev/null
refuses "APP_CLIENT_ID and APP_PRIVATE_KEY" env PATH="$fakebin:$PATH" GH_TOKEN= packaging/brew.sh check-credentials
refuses "scoped strictly to kixel-ai/homebrew-tap" env PATH="$fakebin:$PATH" GH_TOKEN=tok FAKE_TOTAL=2 FAKE_REPOS="kixel-ai/homebrew-tap,kixel-ai/snek" packaging/brew.sh check-credentials
refuses "repos=none" env PATH="$fakebin:$PATH" GH_TOKEN=tok FAKE_TOTAL=0 FAKE_REPOS="" packaging/brew.sh check-credentials
refuses "scoped strictly to kixel-ai/homebrew-tap" env PATH="$fakebin:$PATH" GH_TOKEN=tok FAKE_REPOS="kixel-ai/snek" packaging/brew.sh check-credentials
refuses "failed to read kixel-ai/homebrew-tap branch main" env PATH="$fakebin:$PATH" GH_TOKEN=tok FAKE_BRANCH_FAIL=1 packaging/brew.sh check-credentials

# winget.sh check-credentials positive + negative controls (must never POST).
: >"$work/gh-check.log"
PATH="$fakebin:$PATH" GH_TOKEN=fake-pat FAKE_GH_LOG="$work/gh-check.log" packaging/winget.sh check-credentials >/dev/null
if grep -q -- '--method POST' "$work/gh-check.log"; then fail "winget check-credentials issued a POST write"; fi
PATH="$fakebin:$PATH" GH_TOKEN=fake-pat FAKE_SCOPES="repo, workflow" packaging/winget.sh check-credentials >/dev/null
refuses "WINGET_TOKEN secret is missing or empty" env PATH="$fakebin:$PATH" GH_TOKEN= packaging/winget.sh check-credentials
refuses "WINGET_TOKEN authentication failed" env PATH="$fakebin:$PATH" GH_TOKEN=bad FAKE_USER_FAIL=1 packaging/winget.sh check-credentials
refuses "public_repo and workflow" env PATH="$fakebin:$PATH" GH_TOKEN=tok FAKE_SCOPES="public_repo" packaging/winget.sh check-credentials
refuses "public_repo and workflow" env PATH="$fakebin:$PATH" GH_TOKEN=tok FAKE_SCOPES="workflow" packaging/winget.sh check-credentials
refuses "parent=none" env PATH="$fakebin:$PATH" GH_TOKEN=tok FAKE_IS_FORK=false FAKE_PARENT="" packaging/winget.sh check-credentials
refuses "lacks push permission" env PATH="$fakebin:$PATH" GH_TOKEN=tok FAKE_FORK_PUSH=false packaging/winget.sh check-credentials
refuses "not in microsoft/winget-pkgs" env PATH="$fakebin:$PATH" GH_TOKEN=tok FAKE_AHEAD=2 packaging/winget.sh check-credentials

# winget.sh sync positive + negative controls.
: >"$work/gh-sync.log"
: >"$work/gh-output"
PATH="$fakebin:$PATH" GH_TOKEN=fake-pat GITHUB_OUTPUT="$work/gh-output" FAKE_GH_LOG="$work/gh-sync.log" packaging/winget.sh sync >/dev/null
same "winget sync output" "user=kixelated" "$(cat "$work/gh-output")"
grep -q -- '--method POST' "$work/gh-sync.log" || fail "winget sync did not fast-forward behind fork"
: >"$work/gh-sync-clean.log"
: >"$work/gh-output-clean"
PATH="$fakebin:$PATH" GH_TOKEN=fake-pat GITHUB_OUTPUT="$work/gh-output-clean" FAKE_GH_LOG="$work/gh-sync-clean.log" FAKE_BEHIND=0 packaging/winget.sh sync >/dev/null
if grep -q -- '--method POST' "$work/gh-sync-clean.log"; then fail "winget sync issued POST when already up to date"; fi
refuses "not a fast-forward" env PATH="$fakebin:$PATH" GH_TOKEN=fake-pat GITHUB_OUTPUT="$work/gh-output-bad" FAKE_MERGE_TYPE=merge packaging/winget.sh sync

echo "the packages and the formula are as they should be"
