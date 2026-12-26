#!/usr/bin/env bash
# on.sh HOST COMMAND...
#
# Runs a command of this repository on another host, such as `on.sh azure-x64 rattle/toolchain.sh --build`, on a copy of
# our files as they are now. The host needs rsync. What it writes to .tmp stays there, under ~/.cache/rattle2/remote.
set -euo pipefail

cd "$(dirname "$0")/.."
host=$1
shift
copy=.cache/rattle2/remote/$(hostname)-$(sha256sum <<<"$PWD" | head -c 12)
# macOS has no `flock`, but Perl can take the same lock.
# shellcheck disable=SC2016
take='if command -v flock >/dev/null; then flock -n 9; else perl -e '\''use Fcntl ":flock"; open my $f, ">&=", 9 or die; exit !flock $f, LOCK_EX | LOCK_NB'\''; fi'
# The next copy would replace files that a command still reads.
lock="mkdir -p $copy && exec 9>$copy.lock && { { $take; } || { echo 'error: another command of this worktree runs there' >&2; exit 1; }; } && cd $copy"
# Mirror exactly Git's file list, so --delete also removes files that disappeared from it.
(
	tree=$(mktemp -d)
	trap 'rm -rf "$tree"' EXIT
	git ls-files --cached --others --exclude-standard -z |
		while IFS= read -r -d '' file; do if [ -e "$file" ] || [ -L "$file" ]; then printf '%s\0' "$file"; fi; done |
		rsync -lpt --from0 --files-from=- ./ "$tree/"
	# Without -t only changed files get a fresh remote mtime, even if the local one went backwards.
	rsync -rlp --checksum --delete --exclude=/.tmp -e 'ssh -S none' --rsync-path="$lock && exec rsync" "$tree/" "$host:."
)
# Nix copies a whole folder, unless it is a repository.
exec ssh -S none "$host" "$lock && git init -q && git add -A && exec nix develop --command quest gate --timeout 12h $(printf '%q ' "$@")"
