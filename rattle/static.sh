#!/usr/bin/env bash
# static.sh EXECUTABLE
#
# Fails unless this is an executable for this host's processor that runs on any Linux: it names no loader or library, and no path of Nix or of our home.
set -euo pipefail

case "$(uname -m)" in
x86_64) machine=X86-64 ;;
aarch64) machine=AArch64 ;;
*)
	echo "error: unsupported Linux architecture $(uname -m)" >&2; exit 1
	;;
esac
headers=$(llvm-readobj --elf-output-style=GNU --file-header --program-headers --dynamic "$1")
grep -q "Machine:.*$machine" <<<"$headers" || {
	echo "error: $1 is not an executable for $machine" >&2; exit 1
}
if grep -E 'INTERP|NEEDED|RPATH|RUNPATH' <<<"$headers" >&2 || LC_ALL=C grep -aqF -e /nix/store -e "$HOME/" "$1"; then
	echo "error: $1 needs something of this host" >&2
	exit 1
fi
