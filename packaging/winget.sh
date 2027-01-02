#!/usr/bin/env bash
# winget.sh COMMAND [ARGS...]
#
# WinGet publishing helpers for .github/workflows/release-winget.yml and
# .github/workflows/check-publish-credentials.yml.
#
# Commands:
#   parse-tag TAG                       Validate snek-vX.Y.Z and print X.Y.Z.
#   match-assets                        Read asset names on stdin; require exactly one matching INSTALLERS_REGEX.
#   verify-checksum RELEASE_DIR         Cross-check snek-x86_64-windows.zip against SHA256SUMS.
#   verify-release TAG                  Validate tag, asset regex, SHA256SUMS, and build attestation (read-only).
#   dry-run TAG                         Run verify-release and report dry-run status (no credentials checked).
#   check-credentials                   Read-only check of WINGET_TOKEN scopes and winget-pkgs fork.
#   sync                                Validate WINGET_TOKEN and fast-forward-sync the token owner's winget-pkgs fork.
set -euo pipefail

UPSTREAM=microsoft/winget-pkgs
BRANCH=master
PACKAGE_IDENTIFIER=${PACKAGE_IDENTIFIER:-kixel-ai.snek}
INSTALLERS_REGEX=${INSTALLERS_REGEX:-'^snek-x86_64-windows\.zip$'}
WINDOWS_ASSET=snek-x86_64-windows.zip

work=""
cleanup() {
	[ -z "$work" ] || rm -rf "$work"
}
trap cleanup EXIT

die() {
	echo "error: $*" >&2
	exit 1
}

fail_annotation() {
	echo "::error title=$1::$2" >&2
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

cmd_match_assets() {
	[ $# -eq 0 ] || die "usage: $0 match-assets < asset-names"
	local names matched count
	names=$(tr -d '\r')
	matched=$(grep -E -e "$INSTALLERS_REGEX" <<<"$names" || true)
	count=$(printf '%s\n' "$matched" | awk 'NF { n++ } END { print n + 0 }')
	case $count in
	0)
		echo "Available assets:" >&2
		printf '%s\n' "$names" >&2
		die "no asset matches $INSTALLERS_REGEX"
		;;
	1)
		printf '%s\n' "$matched"
		;;
	*)
		echo "Matched assets:" >&2
		printf '%s\n' "$matched" >&2
		die "expected exactly one asset matching $INSTALLERS_REGEX, found $count"
		;;
	esac
}

cmd_verify_checksum() {
	[ $# -eq 1 ] || die "usage: $0 verify-checksum RELEASE_DIR"
	local dir=$1
	local sums="$dir/SHA256SUMS"
	local asset="$dir/$WINDOWS_ASSET"
	[ -f "$sums" ] || die "missing $sums"
	[ -f "$asset" ] || die "missing release asset $asset"

	local matches count expected actual
	matches=$(awk -v target="$WINDOWS_ASSET" '
		{ sub(/\r$/, "") }
		/^[0-9a-f]{64}  / && NF == 2 && $2 == target { print $1 }
	' "$sums")
	count=$(printf '%s\n' "$matches" | awk 'NF { n++ } END { print n + 0 }')
	case $count in
	0) die "SHA256SUMS has no entry for $WINDOWS_ASSET" ;;
	1) expected=$matches ;;
	*) die "SHA256SUMS has duplicate entries for $WINDOWS_ASSET" ;;
	esac

	actual=$(file_sha256 "$asset")
	[ "$actual" = "$expected" ] || die "sha256 mismatch for $WINDOWS_ASSET: SHA256SUMS has $expected, file has $actual"
}

cmd_verify_release() {
	[ $# -eq 1 ] || die "usage: $0 verify-release TAG"
	local tag=$1
	local version
	version=$(parse_tag "$tag")
	local repo=${GH_REPO:-${GITHUB_REPOSITORY:-kixel-ai/snek}}

	local names matched
	names=$(gh release view "$tag" --repo "$repo" --json assets --jq '.assets[].name' | tr -d '\r') ||
		die "failed to read release $tag from $repo"
	matched=$(cmd_match_assets <<<"$names")
	[ "$matched" = "$WINDOWS_ASSET" ] || die "matched unexpected asset '$matched', expected '$WINDOWS_ASSET'"

	work=$(mktemp -d)
	gh release download "$tag" --repo "$repo" --dir "$work" --pattern SHA256SUMS --clobber
	gh release download "$tag" --repo "$repo" --dir "$work" --pattern "$WINDOWS_ASSET" --clobber
	cmd_verify_checksum "$work"
	gh attestation verify "$work/$WINDOWS_ASSET" \
		--repo "$repo" \
		--source-ref refs/heads/main \
		--signer-workflow "$repo/.github/workflows/release.yml" \
		--deny-self-hosted-runners
	echo "Verified $PACKAGE_IDENTIFIER $version ($tag): asset $matched, SHA256SUMS, and build provenance attestation OK."
}

cmd_dry_run() {
	[ $# -eq 1 ] || die "usage: $0 dry-run TAG"
	local tag=$1
	cmd_verify_release "$tag"
	echo "Dry run OK: verified release asset for $PACKAGE_IDENTIFIER ($tag); skipped winget-pkgs submission and checked no publishing credentials."
}

# Sets WINGET_USER, WINGET_SCOPES, WINGET_FORK, WINGET_AHEAD, WINGET_BEHIND without writing anything.
inspect_credentials() {
	local title=$1
	[ -n "${GH_TOKEN:-}" ] || fail_annotation "$title" "WINGET_TOKEN secret is missing or empty in publish environment."

	local response user scopes
	response=$(gh api --include user --jq .login | tr -d '\r') ||
		fail_annotation "$title" "WINGET_TOKEN authentication failed; could not read token owner."
	user=$(tail -n 1 <<<"$response")
	[ -n "$user" ] || fail_annotation "$title" "WINGET_TOKEN returned an empty GitHub login."
	scopes=$(sed -n 's/^[Xx]-[Oo][Aa]uth-[Ss]copes://p' <<<"$response" | tr -d '[:space:]')
	# winget-pkgs changes its own workflows, so fast-forwarding a fork onto upstream commits
	# touching `.github/workflows/` requires classic `workflow` + `public_repo` (or `repo`).
	if [[ ",$scopes," != *",workflow,"* ]] || [[ ",$scopes," != *",public_repo,"* && ",$scopes," != *",repo,"* ]]; then
		fail_annotation "$title" "WINGET_TOKEN (owner $user) needs classic scopes public_repo and workflow; it has: ${scopes:-none}."
	fi

	local fork="$user/winget-pkgs"
	local repo_info is_fork parent default_branch push_ok
	repo_info=$(gh api "repos/$fork" \
		--jq '[(.fork // false), (.parent.full_name // ""), (.default_branch // ""), (.permissions.push // false)] | @tsv' |
		tr -d '\r') ||
		fail_annotation "$title" "WINGET_TOKEN (owner $user) could not read $fork."
	IFS=$'\t' read -r is_fork parent default_branch push_ok <<<"$repo_info"
	if [ "$is_fork" != true ] || [ "$parent" != "$UPSTREAM" ]; then
		fail_annotation "$title" "$fork is not a fork of $UPSTREAM (fork=${is_fork:-false}, parent=${parent:-none})."
	fi
	if [ "$default_branch" != "$BRANCH" ]; then
		fail_annotation "$title" "$fork default branch is '${default_branch:-none}', expected '$BRANCH'."
	fi
	if [ "$push_ok" != true ]; then
		fail_annotation "$title" "WINGET_TOKEN (owner $user) lacks push permission on $fork."
	fi

	local compare ahead behind
	compare=$(gh api "repos/$UPSTREAM/compare/$BRANCH...$user:winget-pkgs:$BRANCH" \
		--jq '"\(.ahead_by) \(.behind_by)"' | tr -d '\r') ||
		fail_annotation "$title" "Could not compare $fork:$BRANCH with $UPSTREAM:$BRANCH using WINGET_TOKEN."
	read -r ahead behind <<<"$compare"
	[[ $ahead =~ ^[0-9]+$ && $behind =~ ^[0-9]+$ ]] ||
		fail_annotation "$title" "Unexpected compare response '$compare' for $fork:$BRANCH."
	if [ "$ahead" != 0 ]; then
		fail_annotation "$title" "$fork:$BRANCH has $ahead commit(s) not in $UPSTREAM; refusing to merge over them."
	fi

	WINGET_USER=$user
	WINGET_SCOPES=$scopes
	WINGET_FORK=$fork
	WINGET_AHEAD=$ahead
	WINGET_BEHIND=$behind
}

cmd_check_credentials() {
	[ $# -eq 0 ] || die "usage: $0 check-credentials"
	inspect_credentials "WinGet credential check failed"
	echo "WinGet credential check OK: WINGET_TOKEN (owner $WINGET_USER, scopes: $WINGET_SCOPES) can read and push to $WINGET_FORK (fork of $UPSTREAM, ahead=$WINGET_AHEAD, behind=$WINGET_BEHIND); no writes performed."
}

cmd_sync() {
	[ $# -eq 0 ] || die "usage: $0 sync"
	: "${GITHUB_OUTPUT:?}"
	local title="WinGet fork sync failed"
	inspect_credentials "$title"
	echo "user=$WINGET_USER" >>"$GITHUB_OUTPUT"

	if [ "$WINGET_BEHIND" = 0 ]; then
		echo "$WINGET_FORK:$BRANCH is up to date with $UPSTREAM."
		return 0
	fi

	local merge_type
	merge_type=$(gh api --method POST "repos/$WINGET_FORK/merge-upstream" -f branch="$BRANCH" --jq .merge_type | tr -d '\r') ||
		fail_annotation "$title" "GitHub refused to fast-forward $WINGET_FORK:$BRANCH by $WINGET_BEHIND commit(s); see the error above."
	case "$merge_type" in
	fast-forward) echo "Fast-forwarded $WINGET_FORK:$BRANCH by $WINGET_BEHIND commit(s)." ;;
	none) echo "$WINGET_FORK:$BRANCH was already synced by another run." ;;
	*) fail_annotation "$title" "GitHub synced $WINGET_FORK:$BRANCH by '$merge_type', not a fast-forward." ;;
	esac
}

case "${1:-}" in
parse-tag)
	shift
	parse_tag "$@"
	;;
match-assets)
	shift
	cmd_match_assets "$@"
	;;
verify-checksum)
	shift
	cmd_verify_checksum "$@"
	;;
verify-release)
	shift
	cmd_verify_release "$@"
	;;
dry-run)
	shift
	cmd_dry_run "$@"
	;;
check-credentials)
	shift
	cmd_check_credentials "$@"
	;;
sync)
	shift
	cmd_sync "$@"
	;;
*)
	die "usage: $0 parse-tag|match-assets|verify-checksum|verify-release|dry-run|check-credentials|sync [args...]"
	;;
esac
