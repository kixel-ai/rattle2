#!/usr/bin/env bash
# Run on a Linux host with unprivileged user namespaces, after snek toolchain.
set -euo pipefail
snek=$(realpath "$1")
cd "$(dirname "$0")/../.."
unset SNEK_RUNNER CARGO_MANIFEST_DIR
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# shellcheck source=snek/tests/without-nix.sh
source snek/tests/without-nix.sh
mkdir -p "$work/repo/rattle/corpus"
cp snek.toml "$work/repo"
cp -r rattle/{spike,record,sha256,snek_builds,snek_key,snek_ledger,snek_plan,snek_runner,snek_schedule,snek_standing} "$work/repo/rattle"
cd "$work/repo"
git init -q
# ProtectKernelTunables makes /proc/sys read-only. The compiler still has /proc/self/exe.
# shellcheck disable=SC2016
unshare -Urnm sh -eu -c '
	mount --bind /proc/sys /proc/sys
	mount -o remount,bind,ro /proc/sys
	findmnt -no OPTIONS /proc/sys | grep -w ro
	"$1" prove --no-cache spike snek_runner
' sh "$snek" 2>&1 | tee "$work/log"
grep -F 'rattle/spike: proven' "$work/log"
grep -F 'rattle/snek_runner: conditional' "$work/log"
grep -E '^passed .*snek_runner.image' "$work/log"
