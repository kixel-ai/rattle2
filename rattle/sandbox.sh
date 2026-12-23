#!/usr/bin/env bash
# sandbox.sh [--offline] [--build CHECKOUT] [--proofs | --read-proofs | --proofs-in FOLDER] [--trials] [--bind | --ro-bind FROM TO]... COMMAND...
#
# Runs a command on the pinned Rattle, whose repository is code we don't trust. It sees the Nix store, the checkout at
# /rattle and this folder at /ours (all read-only) and a home directory of its own, but not ours, our environment or the
# sockets in our folders. Without --offline it shares our network, so it can also reach what listens on localhost.
# With --build it gets that checkout instead, and can write to it. With --proofs it also gets the proven standard library
# at /stdlib, and .tmp/proofs at /proofs, which only one such command uses at a time. --read-proofs is the same for code
# that mustn't write proofs, or files that later commands see: its /proofs is read-only, and its home directory is empty.
# With --proofs-in it gets that folder at /proofs instead, for a job that runs beside others, and .tmp/proofs only to read,
# at /seed. With --trials it gets the library and .tmp/trials, which no proof reads, at /trials. The last two add a folder
# of ours.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=rattle/pin.sh
source "$repo/rattle/pin.sh"

network=()
checkout=(--ro-bind "$RATTLE_CACHE/src")
folders=()
# use (--bind | --ro-bind) FOLDER PLACE: gives the command this folder of outputs, after any other that uses it, and the
# standard library.
use() {
	mkdir -p "$2"
	folders+=(--ro-bind "$STDLIB" /stdlib "$1" "$2" "$3")
	exec 7>"$2.lock"
	flock 7
}
while :; do
	case ${1:-} in
	--offline) network=(--unshare-net) && shift ;;
	--build) checkout=(--bind "$2") && shift 2 ;;
	--proofs) use --bind "$repo/.tmp/proofs" /proofs && shift ;;
	--read-proofs) use --ro-bind "$repo/.tmp/proofs" /proofs && folders+=(--tmpfs /home/build) && shift ;;
	--proofs-in)
		mkdir -p "$repo/.tmp/proofs"
		use --bind "$(realpath -m "$2")" /proofs
		folders+=(--ro-bind "$repo/.tmp/proofs" /seed)
		shift 2
		;;
	--trials) use --bind "$repo/.tmp/trials" /trials && shift ;;
	--bind | --ro-bind) folders+=("$1" "$2" "$3") && shift 3 ;;
	*) break ;;
	esac
done

# Ubuntu lets a program use a user namespace only if AppArmor has a profile for it. It has one for this path, and none
# for Nix's.
bwrap=bwrap
if [ -x /usr/bin/bwrap ] && [ "$(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns 2>/dev/null)" = 1 ]; then
	bwrap=/usr/bin/bwrap
fi

root=$(nix build --no-link --print-out-paths "$repo#rattle-root")
mkdir -p "$RATTLE_CACHE/home" "$RATTLE_CACHE/roots"
# Without this link, a garbage collection of Nix deletes the folder while a long build still uses it.
nix-store --realise "$root" --add-root "$RATTLE_CACHE/roots/${root##*/}" >/dev/null
# The loader looks up libraries only in a cache beside its own files, which `ldconfig` writes below.
glibc=$(dirname "$(dirname "$(realpath "$root/usr/lib64/ld-linux-x86-64.so.2")")")

# shellcheck disable=SC2016 # The inner Bash expands them.
exec "$bwrap" --unshare-user --unshare-ipc --unshare-pid --unshare-uts --unshare-cgroup-try --die-with-parent --new-session \
	--clearenv --setenv PATH /usr/bin --setenv HOME /home/build --setenv USER build --setenv LANG C.UTF-8 --setenv TERM dumb \
	--ro-bind /nix/store /nix/store --tmpfs "$glibc/etc" --ro-bind "$root/usr" /usr \
	--symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
	--ro-bind-data 8 /etc/passwd --ro-bind-data 9 /etc/hosts --ro-bind "$(realpath /etc/resolv.conf)" /etc/resolv.conf \
	--ro-bind "$root/etc/ssl" /etc/ssl --setenv SSL_CERT_FILE /etc/ssl/certs/ca-bundle.crt \
	--proc /proc --dev /dev --tmpfs /tmp \
	--bind "$RATTLE_CACHE/home" /home/build "${checkout[@]}" /rattle --ro-bind "$repo/rattle" /ours "${folders[@]}" \
	"${network[@]}" --chdir /rattle/rattle \
	bash -c 'ldconfig -C "$0/etc/ld.so.cache" -f /dev/null /usr/lib64 && exec "$@"' "$glibc" "$@" \
	8<<<"build:x:$(id -u):$(id -g)::/home/build:/bin/bash" 9<<<"127.0.0.1 localhost"
