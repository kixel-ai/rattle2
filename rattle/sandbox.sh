#!/usr/bin/env bash
# sandbox.sh [--offline] [--build CHECKOUT] COMMAND...
#
# Runs a command on the pinned Rattle, whose repository is code we don't trust. It sees the Nix store, the checkout at
# /rattle and this folder at /ours (all read-only) and a home directory of its own, but not ours, our environment or the
# sockets in our folders. Without --offline it shares our network, so it can also reach what listens on localhost.
# With --build it gets that checkout instead, and can write to it.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=rattle/pin.sh
source "$repo/rattle/pin.sh"

network=()
if [ "${1:-}" = --offline ]; then
	network=(--unshare-net)
	shift
fi
checkout=(--ro-bind "$RATTLE_CACHE/src")
if [ "${1:-}" = --build ]; then
	checkout=(--bind "$2")
	shift 2
fi

root=$(nix build --no-link --print-out-paths "$repo#rattle-root")
mkdir -p "$RATTLE_CACHE/home"
# The loader looks up libraries only in a cache beside its own files, which `ldconfig` writes below.
glibc=$(dirname "$(dirname "$(realpath "$root/usr/lib64/ld-linux-x86-64.so.2")")")

# shellcheck disable=SC2016 # The inner Bash expands them.
exec bwrap --unshare-user --unshare-ipc --unshare-pid --unshare-uts --unshare-cgroup-try --die-with-parent --new-session \
	--clearenv --setenv PATH /usr/bin --setenv HOME /home/build --setenv USER build --setenv LANG C.UTF-8 --setenv TERM dumb \
	--ro-bind /nix/store /nix/store --tmpfs "$glibc/etc" --ro-bind "$root/usr" /usr \
	--symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
	--ro-bind-data 8 /etc/passwd --ro-bind-data 9 /etc/hosts --ro-bind "$(realpath /etc/resolv.conf)" /etc/resolv.conf \
	--ro-bind "$root/etc/ssl" /etc/ssl --setenv SSL_CERT_FILE /etc/ssl/certs/ca-bundle.crt \
	--proc /proc --dev /dev --tmpfs /tmp \
	--bind "$RATTLE_CACHE/home" /home/build "${checkout[@]}" /rattle --ro-bind "$repo/rattle" /ours \
	"${network[@]}" --chdir /rattle/rattle \
	bash -c 'ldconfig -C "$0/etc/ld.so.cache" -f /dev/null /usr/lib64 && exec "$@"' "$glibc" "$@" \
	8<<<"build:x:$(id -u):$(id -g)::/home/build:/bin/bash" 9<<<"127.0.0.1 localhost"
