#!/usr/bin/env bash
# A successful nightly on another commit (including a newer main) cannot authorize this release.
set -euo pipefail
[[ $GITHUB_REF == refs/heads/main && $GITHUB_SHA =~ ^[0-9a-f]{40}$ ]] || exit 1
actions="repos/$GITHUB_REPOSITORY/actions"
runs="$actions/workflows/x86-nightly.yml/runs"
run=$(gh api "$runs?branch=main&head_sha=$GITHUB_SHA&status=success&per_page=1" |
	jq -er --arg sha "$GITHUB_SHA" --arg repo "$GITHUB_REPOSITORY" '
		.workflow_runs[0] | select(
			.path == ".github/workflows/x86-nightly.yml" and .head_repository.full_name == $repo and
			.head_branch == "main" and .head_sha == $sha and .conclusion == "success" and
			(.event == "schedule" or .event == "workflow_dispatch")
		) | .id | numbers') || {
		echo "::error::No successful x86-64 nightly on main for $GITHUB_SHA. Dispatch x86-nightly.yml on that commit first." >&2
		exit 1
	}
# A successful workflow can have skipped jobs. Require every job on the winning attempt.
gh api "$actions/runs/$run/jobs" | jq -e '
	.total_count > 0 and .total_count == (.jobs | length) and all(.jobs[]; .conclusion == "success")
'
