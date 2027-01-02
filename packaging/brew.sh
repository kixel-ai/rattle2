#!/usr/bin/env bash
# brew.sh COMMAND [ARGS...]
#
# Homebrew tap publishing helpers for .github/workflows/release-brew.yml and
# .github/workflows/check-publish-credentials.yml.
#
# Commands:
#   parse-tag TAG                       Validate snek-vX.Y.Z and print X.Y.Z.
#   download TAG RELEASE_DIR            Download tarballs + SHA256SUMS and verify attestations.
#   render TAG RELEASE_DIR OUT_FORMULA  Cross-check SHA256SUMS, render Formula/snek.rb, validate with ruby.
#   stage TAG FORMULA TAP_DIR           Seed README.md if absent, write Formula/snek.rb, commit if changed.
#   push TAP_DIR                        Push HEAD to origin/main using TAP_TOKEN via env (never .git/config).
#   check-credentials                   Read-only check of a minted GitHub App token for kixel-ai/homebrew-tap.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
PLATFORMS=(aarch64-darwin aarch64-linux x86_64-linux)
TAP_REPO=kixel-ai/homebrew-tap

die() {
	echo "error: $*" >&2
	exit 1
}

parse_tag() {
	local tag=${1:-}
	local LC_ALL=C
	[[ $tag != *$'\n'* && $tag != *$'\r'* && $tag =~ ^snek-v([0-9]+\.[0-9]+\.[0-9]+)$ ]] ||
		die "$tag isn't a tag such as snek-v0.4.0"
	printf '%s\n' "${BASH_REMATCH[1]}"
}

file_sha256() {
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum <"$1" | awk '{ print $1 }'
	else
		shasum -a 256 <"$1" | awk '{ print $1 }'
	fi
}

lookup_checksum() {
	local sums=$1 file=$2
	[ -f "$sums" ] || die "missing $sums"
	local matches count
	matches=$(awk -v target="$file" '
		{ sub(/\r$/, "") }
		/^[0-9a-f]{64}  / && NF == 2 && $2 == target { print $1 }
	' "$sums")
	count=$(printf '%s\n' "$matches" | awk 'NF { n++ } END { print n + 0 }')
	case $count in
	0) die "SHA256SUMS has no entry for $file" ;;
	1) printf '%s\n' "$matches" ;;
	*) die "SHA256SUMS has duplicate entries for $file" ;;
	esac
}

cmd_download() {
	[ $# -eq 2 ] || die "usage: $0 download TAG RELEASE_DIR"
	local tag=$1 dir=$2
	parse_tag "$tag" >/dev/null
	local repo=${GH_REPO:-kixel-ai/snek}
	mkdir -p "$dir"
	gh release download "$tag" --repo "$repo" --dir "$dir" --pattern SHA256SUMS --clobber
	[ -f "$dir/SHA256SUMS" ] || die "missing downloaded SHA256SUMS for $tag"
	local platform file
	for platform in "${PLATFORMS[@]}"; do
		file="snek-${platform}.tar.gz"
		gh release download "$tag" --repo "$repo" --dir "$dir" --pattern "$file" --clobber
		[ -f "$dir/$file" ] || die "missing downloaded release asset $file for $tag"
		gh attestation verify "$dir/$file" \
			--repo "$repo" \
			--source-ref refs/heads/main \
			--signer-workflow "$repo/.github/workflows/release.yml" \
			--deny-self-hosted-runners
	done
}

cmd_render() {
	[ $# -eq 3 ] || die "usage: $0 render TAG RELEASE_DIR OUT_FORMULA"
	local tag=$1 dir=$2 out=$3
	local version
	version=$(parse_tag "$tag")
	local sums="$dir/SHA256SUMS"
	[ -f "$sums" ] || die "missing $sums"

	local platform file expected actual expected_read=""
	for platform in "${PLATFORMS[@]}"; do
		file="snek-${platform}.tar.gz"
		[ -f "$dir/$file" ] || die "missing release asset $dir/$file"
		expected=$(lookup_checksum "$sums" "$file")
		actual=$(file_sha256 "$dir/$file")
		[ "$actual" = "$expected" ] || die "sha256 mismatch for $file: SHA256SUMS has $expected, file has $actual"
		expected_read+="${platform} https://github.com/kixel-ai/snek/releases/download/${tag}/${file} ${expected}"$'\n'
	done

	mkdir -p "$(dirname "$out")"
	"$ROOT/packaging/render-brew.py" "$version" "$dir" >"$out"
	ruby -c "$out" >/dev/null
	local actual_read
	actual_read=$(ruby "$ROOT/packaging/read-brew.rb" "$out")$'\n'
	if [ "$actual_read" != "$expected_read" ]; then
		die "rendered formula $out did not match expected URLs and hashes"
	fi
}

cmd_stage() {
	[ $# -eq 3 ] || die "usage: $0 stage TAG FORMULA TAP_DIR"
	local tag=$1 formula=$2 tap=$3
	local version
	version=$(parse_tag "$tag")
	[ -f "$formula" ] || die "missing rendered formula $formula"
	ruby -c "$formula" >/dev/null

	local read_out platform expected_prefix
	read_out=$(ruby "$ROOT/packaging/read-brew.rb" "$formula")
	for platform in "${PLATFORMS[@]}"; do
		expected_prefix="${platform} https://github.com/kixel-ai/snek/releases/download/${tag}/snek-${platform}.tar.gz "
		grep -qF -- "$expected_prefix" <<<"$read_out" ||
			die "formula $formula does not reference ${tag}/snek-${platform}.tar.gz"
	done

	[ -d "$tap/.git" ] || die "$tap is not a git checkout"

	local abs_formula
	abs_formula=$(cd "$(dirname "$formula")" && pwd)/$(basename "$formula")

	(
		cd "$tap"
		if [ ! -f README.md ]; then
			cat >README.md <<'EOF'
# kixel-ai Homebrew tap

Homebrew formulae for [kixel-ai](https://github.com/kixel-ai) tools.

```bash
brew tap kixel-ai/tap
brew install kixel-ai/tap/snek
```

Formulae here are generated automatically by the
[release-brew workflow](https://github.com/kixel-ai/snek/blob/main/.github/workflows/release-brew.yml)
in `kixel-ai/snek`. Do not edit by hand; edit `.github/homebrew/Formula/snek.rb.tmpl` in `kixel-ai/snek` instead.
EOF
			git add README.md
		fi
		mkdir -p Formula
		if [ -f Formula/snek.rb ]; then
			local current
			current=$(sed -n 's/^  version "\([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\)"$/\1/p' Formula/snek.rb | head -n 1)
			if [ -n "$current" ]; then
				local c_maj c_min c_pat n_maj n_min n_pat
				IFS='.' read -r c_maj c_min c_pat <<<"$current"
				IFS='.' read -r n_maj n_min n_pat <<<"$version"
				if ((10#$n_maj < 10#$c_maj || (10#$n_maj == 10#$c_maj && 10#$n_min < 10#$c_min) || (10#$n_maj == 10#$c_maj && 10#$n_min == 10#$c_min && 10#$n_pat < 10#$c_pat))); then
					die "refusing to downgrade Formula/snek.rb from v${current} to v${version}"
				fi
			fi
		fi
		cp "$abs_formula" Formula/snek.rb
		git add Formula/snek.rb

		if git diff --cached --quiet; then
			echo "No changes to commit (Formula/snek.rb already up to date for $tag)."
			exit 0
		fi

		GIT_AUTHOR_NAME="${GIT_AUTHOR_NAME:-kixel-ai-homebrew-tap}" \
			GIT_AUTHOR_EMAIL="${GIT_AUTHOR_EMAIL:-kixel-ai-homebrew-tap[bot]@users.noreply.github.com}" \
			GIT_COMMITTER_NAME="${GIT_COMMITTER_NAME:-kixel-ai-homebrew-tap}" \
			GIT_COMMITTER_EMAIL="${GIT_COMMITTER_EMAIL:-kixel-ai-homebrew-tap[bot]@users.noreply.github.com}" \
			git commit -m "snek: bump to v${version}"
	)
}

cmd_push() {
	[ $# -eq 1 ] || die "usage: $0 push TAP_DIR"
	local tap=$1
	[ -d "$tap/.git" ] || die "$tap is not a git checkout"
	[ -n "${TAP_TOKEN:-}" ] || die "TAP_TOKEN is empty"

	if git -C "$tap" rev-parse --verify refs/remotes/origin/main >/dev/null 2>&1 &&
		[ "$(git -C "$tap" rev-parse HEAD)" = "$(git -C "$tap" rev-parse refs/remotes/origin/main)" ]; then
		echo "No new commit to push to $TAP_REPO."
		return 0
	fi

	local auth
	auth=$(printf 'x-access-token:%s' "$TAP_TOKEN" | base64 | tr -d '\n')
	GIT_CONFIG_COUNT=1 \
		GIT_CONFIG_KEY_0="http.https://github.com/.extraheader" \
		GIT_CONFIG_VALUE_0="AUTHORIZATION: basic $auth" \
		git -C "$tap" push origin HEAD:refs/heads/main
}

cmd_check_credentials() {
	[ $# -eq 0 ] || die "usage: $0 check-credentials"
	[ -n "${GH_TOKEN:-}" ] || die "minted GitHub App token is empty (check APP_CLIENT_ID and APP_PRIVATE_KEY)"

	local summary total names
	summary=$(gh api installation/repositories \
		--jq '"\(.total_count)|\(.repositories | map(.full_name) | join(","))"' |
		tr -d '\r') ||
		die "failed to query installation/repositories with minted GitHub App token (check APP_CLIENT_ID and APP_PRIVATE_KEY)"
	IFS='|' read -r total names <<<"$summary"
	if [ "$total" != 1 ] || [ "$names" != "$TAP_REPO" ]; then
		die "GitHub App token must be scoped strictly to $TAP_REPO (total_count=${total:-missing}, repos=${names:-none})"
	fi

	local branch
	branch=$(gh api "repos/$TAP_REPO/branches/main" --jq .name | tr -d '\r') ||
		die "failed to read $TAP_REPO branch main with minted GitHub App token"
	[ "$branch" = main ] || die "unexpected branch '$branch' reading $TAP_REPO"

	echo "Homebrew tap credential check OK: token is scoped strictly to $TAP_REPO (branch $branch, minted with contents: write); no writes performed."
}

case "${1:-}" in
parse-tag)
	shift
	parse_tag "$@"
	;;
download)
	shift
	cmd_download "$@"
	;;
render)
	shift
	cmd_render "$@"
	;;
stage)
	shift
	cmd_stage "$@"
	;;
push)
	shift
	cmd_push "$@"
	;;
check-credentials)
	shift
	cmd_check_credentials "$@"
	;;
*)
	die "usage: $0 parse-tag|download|render|stage|push|check-credentials [args...]"
	;;
esac
