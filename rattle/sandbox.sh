#!/usr/bin/env bash
# sandbox.sh [--offline] COMMAND...
#
# Runs a command on the pinned Rattle, whose repository is code we don't trust. It sees the Nix store, the checkout at
# /rattle, this folder at /ours (read-only) and a home directory of its own, but not ours, our environment or our sockets.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=rattle/pin.sh
source "$repo/rattle/pin.sh"

network=()
if [ "${1:-}" = --offline ]; then
	network=(--unshare-net)
	shift
fi

root=$(nix build --no-link --print-out-paths "$repo#rattle-root")
mkdir -p "$RATTLE_CACHE/home"

exec bwrap --unshare-user --unshare-ipc --unshare-pid --unshare-uts --unshare-cgroup-try --die-with-parent --new-session \
	--clearenv --setenv PATH /usr/bin --setenv LD_LIBRARY_PATH /usr/lib64 --setenv HOME /home/build --setenv USER build --setenv LANG C.UTF-8 --setenv TERM dumb \
	--ro-bind /nix/store /nix/store --ro-bind "$root/usr" /usr \
	--symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
	--ro-bind-data 8 /etc/passwd --ro-bind-data 9 /etc/hosts --ro-bind "$(realpath /etc/resolv.conf)" /etc/resolv.conf \
	--ro-bind "$root/etc/ssl" /etc/ssl --setenv SSL_CERT_FILE /etc/ssl/certs/ca-bundle.crt \
	--proc /proc --dev /dev --tmpfs /tmp \
	--bind "$RATTLE_CACHE/home" /home/build --bind "$RATTLE_CACHE/src" /rattle --ro-bind "$repo/rattle" /ours \
	"${network[@]}" --chdir /rattle/rattle "$@" \
	8<<<"build:x:$(id -u):$(id -g)::/home/build:/bin/bash" 9<<<"127.0.0.1 localhost"
