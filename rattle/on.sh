#!/usr/bin/env bash
# on.sh HOST COMMAND...
#
# Runs a command of this repository on another host, such as `on.sh azure-x64 rattle/toolchain.sh --build`, on a copy of
# our files as they are now. What it writes to .tmp stays there, under ~/.cache/rattle2/remote.
set -euo pipefail

cd "$(dirname "$0")/.."
host=$1
shift
copy=.cache/rattle2/remote/$(hostname)-$(sha256sum <<<"$PWD" | head -c 12)
# The next copy would replace files that a command still reads.
lock="mkdir -p $copy && exec 9>$copy.lock && { flock -n 9 || { echo 'error: another command of this worktree runs there' >&2; exit 1; }; } && cd $copy"
git ls-files --cached --others --exclude-standard -z |
	while IFS= read -r -d '' file; do if [ -e "$file" ]; then printf '%s\0' "$file"; fi; done |
	tar --create --null --files-from - |
	# Nix copies a whole folder, unless it is a repository.
	ssh -S none "$host" "$lock && find . -mindepth 1 -maxdepth 1 ! -name .tmp -exec rm -rf {} + && tar --extract && git init -q && git add -A"
exec ssh -S none "$host" "$lock && exec nix develop --command quest gate --timeout 12h $(printf '%q ' "$@")"
