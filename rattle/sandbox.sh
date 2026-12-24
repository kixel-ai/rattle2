#!/usr/bin/env bash
# sandbox.sh [--offline] [--empty-home] [--build CHECKOUT] [--proofs | --read-proofs | --proofs-in FOLDER] [--bind | --ro-bind FROM TO]... COMMAND...
# sandbox.sh --sealed ROOT [--ro-bind FROM TO]... COMMAND...
# sandbox.sh --root
#
# Runs a command on the pinned Rattle, whose repository is code we don't trust. It sees the Nix store, the checkout at
# /rattle and this folder at /ours (all read-only) and a home directory of its own, but not ours, our environment or the
# sockets in our folders. Without --offline it shares our network, so it can also reach what listens on localhost.
# With --build it gets that checkout instead, and can write to it. With --proofs it also gets the proven standard library
# at /stdlib, and .tmp/proofs at /proofs, which only one such command uses at a time. --read-proofs is the same for code
# that mustn't write proofs, or files that later commands see: its /proofs is read-only, and its home directory is empty.
# With --proofs-in it gets that folder at /proofs instead. The last two add a folder of ours. That home directory is one for
# all our checkouts, and builds of Rattle run what is in it, so third-party code gets --empty-home.
#
# With --sealed, which is for the steps of `snek`, it has no network, no checkout, nothing of this folder and an empty home:
# only what follows, and an empty /proofs. Its output has to leave through a pipe. ROOT is what --root prints.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
# A sealed one gets nothing of the pinned Rattle but what follows.
RATTLE_COMMIT='' RATTLE_CACHE='' STDLIB=''
if [ "${1:-}" != --sealed ]; then
	pins=$("$repo/rattle/snek.sh" pins)
	eval "$pins"
fi

network=()
checkout=(--ro-bind "$RATTLE_CACHE/src" /rattle)
folders=()
home=(--bind "$RATTLE_CACHE/home" /home/build)
ours=(--ro-bind "$repo/rattle" /ours)
folder=/rattle/rattle
# They depend on the flake, and not on which Rattle is pinned.
roots=${XDG_CACHE_HOME:-$HOME/.cache}/rattle2/roots
root=
# use (--bind | --ro-bind) FOLDER: gives the command this folder at /proofs, after any other that uses it, and the standard
# library.
use() {
	mkdir -p "$2"
	folders+=(--ro-bind "$STDLIB" /stdlib "$1" "$2" /proofs)
	exec 7>"$2.lock"
	flock 7
}
while :; do
	case ${1:-} in
	--root)
		[ $# = 1 ]
		break
		;;
	--sealed)
		root=$2 network=(--unshare-net) checkout=() ours=() folder=/
		home=(--tmpfs /home/build) folders=(--tmpfs /proofs)
		shift 2
		;;
	--offline) network=(--unshare-net) && shift ;;
	--empty-home) home=(--tmpfs /home/build) && shift ;;
	--build) checkout=(--bind "$2" /rattle) && shift 2 ;;
	--proofs) use --bind "$repo/.tmp/proofs" && shift ;;
	--read-proofs) use --ro-bind "$repo/.tmp/proofs" && folders+=(--tmpfs /home/build) && shift ;;
	--proofs-in) use --bind "$(realpath -m "$2")" && shift 2 ;;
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

if [ -z "$root" ]; then
	mkdir -p "$RATTLE_CACHE/home" "$roots"
	# Nix takes a while to say where the root is, and says the same for the same flake on the same kind of host.
	flake=$({ uname -m && sha256sum <"$repo/flake.nix" && sha256sum <"$repo/flake.lock"; } | sha256sum)
	# Nix remembers this path as what keeps the root from its garbage collection, so no other link may lead to it.
	link=$(realpath "$roots")/flake-${flake%% *}
	if [ ! -e "$link" ]; then
		{
			flock 6
			[ -e "$link" ] || nix build --out-link "$link" "$repo#rattle-root" 6>&-
		} 6>"$link.lock"
	fi
	root=$(readlink "$link")
	if [ "${1:-}" = --root ]; then echo "$root" && exit; fi
fi
# The loader looks up libraries only in a cache beside its own files.
glibc=$(dirname "$(dirname "$(realpath "$root/usr/lib64/ld-linux-x86-64.so.2")")")
libraries=$roots/${root##*/}.ld.so.cache
if [ ! -e "$libraries" ]; then
	mkdir -p "$roots"
	new=$(mktemp "$libraries.XXXXXX")
	trap 'rm -f "$new"' EXIT
	# Only the root's own `ldconfig` and the root decide what it says, so each that runs at once writes the same.
	"$bwrap" --unshare-all --die-with-parent --clearenv --setenv PATH /usr/bin --ro-bind /nix/store /nix/store \
		--ro-bind "$root/usr" /usr --symlink usr/lib64 /lib64 --proc /proc --dev /dev --tmpfs /tmp \
		bash -c 'ldconfig -C /tmp/cache -f /dev/null /usr/lib64 && cat /tmp/cache' >"$new"
	mv -T "$new" "$libraries"
fi

exec "$bwrap" --unshare-user --unshare-ipc --unshare-pid --unshare-uts --unshare-cgroup-try --die-with-parent --new-session \
	--clearenv --setenv PATH /usr/bin --setenv HOME /home/build --setenv USER build --setenv LANG C.UTF-8 --setenv TERM dumb \
	--setenv RATTLE_COMMIT "$RATTLE_COMMIT" \
	--ro-bind /nix/store /nix/store --tmpfs "$glibc/etc" --ro-bind "$libraries" "$glibc/etc/ld.so.cache" \
	--ro-bind "$root/usr" /usr \
	--symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
	--ro-bind-data 8 /etc/passwd --ro-bind-data 9 /etc/hosts --ro-bind "$(realpath /etc/resolv.conf)" /etc/resolv.conf \
	--ro-bind "$root/etc/ssl" /etc/ssl --setenv SSL_CERT_FILE /etc/ssl/certs/ca-bundle.crt \
	--proc /proc --dev /dev --tmpfs /tmp \
	"${home[@]}" "${checkout[@]}" "${ours[@]}" "${folders[@]}" "${network[@]}" --chdir "$folder" \
	-- "$@" \
	8<<<"build:x:$(id -u):$(id -g)::/home/build:/bin/bash" 9<<<"127.0.0.1 localhost"
