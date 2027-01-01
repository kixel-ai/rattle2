#!/usr/bin/env bash
# Exercise the publish guard without a token or a network.
set -euo pipefail
export GITHUB_REPOSITORY=kixel-ai/snek GITHUB_REF=refs/heads/main
export GITHUB_SHA=0123456789abcdef0123456789abcdef01234567
gh() {
	[[ $1 == api ]] || exit 2
	case "$2" in
	"repos/$GITHUB_REPOSITORY/actions/workflows/x86-nightly.yml/runs?branch=main&head_sha=$GITHUB_SHA&status=success&per_page=1")
		echo "$response"
		;;
	"repos/$GITHUB_REPOSITORY/actions/runs/42/jobs") echo "$jobs" ;;
	*) exit 2 ;;
	esac
}
export -f gh
export response jobs
response='{"workflow_runs":[{"id":42,"path":".github/workflows/x86-nightly.yml","head_repository":{"full_name":"kixel-ai/snek"},"head_branch":"main","head_sha":"'$GITHUB_SHA'","event":"workflow_dispatch","conclusion":"success"}]}'
jobs='{"total_count":1,"jobs":[{"conclusion":"success"}]}'
scripts/require-nightly.sh
reject() {
	if scripts/require-nightly.sh >/dev/null 2>&1; then
		echo "nightly guard accepted $1" >&2
		exit 1
	fi
}
response='{"workflow_runs":[]}' reject "no runs"
response=${response/$GITHUB_SHA/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa} reject "another commit"
response=${response/success/failure} reject "a failed run"
response=${response/main/topic} reject "another branch"
jobs=${jobs/success/skipped} reject "a skipped job"
jobs='{"total_count":0,"jobs":[]}' reject "no jobs"
