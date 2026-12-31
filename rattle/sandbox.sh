#!/usr/bin/env bash
# sandbox.sh [--offline] [--empty-home] [--build CHECKOUT] [--proofs | --read-proofs | --proofs-in FOLDER] [--bind | --ro-bind FROM TO]... COMMAND...
#
# Runs a command on the pinned Rattle, whose repository is code we don't trust. It sees the Nix store, the checkout at
# /rattle and this folder at /ours (all read-only) and a home directory of its own, but not ours, our environment or the
# sockets in our folders. Without --offline it shares our network, so it can also reach what listens on localhost.
# With --build it gets that checkout instead, can write to it, and has the tools to download and build Rattle. With
# --proofs it also gets the proven standard library at /stdlib, and .tmp/proofs at /proofs, which only one such command
# uses at a time. --read-proofs is the same for code that mustn't write proofs, or files that later commands see: its
# /proofs is read-only, and its home directory is empty. With --proofs-in it gets that folder at /proofs instead. The
# last two add a folder of ours. That home directory is one for all our checkouts, and builds of Rattle run what is in
# it, so third-party code gets --empty-home.
#
# It is for scripts that run untrusted corpus programs and FHS builds. Trusted
# proof steps use snek's Rust-staged runner instead.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
pins=$("$repo/rattle/snek.sh" pins)
eval "$pins"

network=()
checkout=(--ro-bind "$RATTLE_CACHE/src" /rattle)
package=rattle-root certificates=()
folders=()
lock_fd=()
home=(--bind "$RATTLE_CACHE/home" /home/build)
ours=(--ro-bind "$repo/rattle" /ours)
# The loader's cache depends on that /usr, and not on which Rattle is pinned.
roots=${XDG_CACHE_HOME:-$HOME/.cache}/snek/rattle/roots
# use (--bind | --ro-bind) FOLDER: gives the command this folder at /proofs, after any other that uses it, and the standard
# library.
use() {
	mkdir -p "$2"
	folders+=(--ro-bind "$STDLIB" /stdlib "$1" "$2" /proofs)
	exec 7>"$2.lock"
	flock 7
	lock_fd=(--sync-fd 7)
}
while :; do
	case ${1:-} in
	--offline) network=(--unshare-net) && shift ;;
	--empty-home) home=(--tmpfs /home/build) && shift ;;
	--build) checkout=(--bind "$2" /rattle) && package=rattle-bootstrap-root && shift 2 ;;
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

mkdir -p "$RATTLE_CACHE/home" "$roots"
# Nix takes a while to say where the root is, and says the same for the same flake on the same kind of host.
flake=$({ uname -m && sha256sum <"$repo/nix/rattle-root.nix" && sha256sum <"$repo/flake.lock"; } | sha256sum)
# Nix remembers this path as what keeps the root from its garbage collection, so no other link may lead to it.
link=$(realpath "$roots")/$package-${flake%% *}
if [ ! -e "$link" ]; then
	{
		flock 6
		[ -e "$link" ] || nix build --out-link "$link" "$repo#$package" 6>&- 7>&-
	} 6>"$link.lock"
fi
root=$(readlink "$link")
if [ "$package" != rattle-root ]; then
	certificates=(--ro-bind "$root/etc/ssl" /etc/ssl --setenv SSL_CERT_FILE /etc/ssl/certs/ca-bundle.crt)
fi
# The loader looks up libraries only in a cache beside its own files. The root
# contains the host's loader, so the same sandbox works on x86-64 and ARM64.
case "$(uname -m)" in
x86_64) loader=usr/lib64/ld-linux-x86-64.so.2 ;;
aarch64)
	for candidate in usr/lib/ld-linux-aarch64.so.1 usr/lib64/ld-linux-aarch64.so.1; do
		[ -e "$root/$candidate" ] && {
			loader=$candidate; break
		}
	done
	[ -n "${loader:-}" ] || {
		echo "error: $root has no ARM64 dynamic loader" >&2; exit 1
	}
	;;
*)
	echo "error: unsupported Linux architecture $(uname -m)" >&2; exit 1
	;;
esac
loader_dir=/$(dirname "$loader")
glibc=$(dirname "$(dirname "$(realpath "$root/$loader")")")
# Inside systemd-nspawn (e.g. CI runner slots), locked masks under /proc prevent
# mounting a fresh procfs for a new PID namespace (`bwrap --unshare-pid --proc /proc`).
# Keep `--unshare-pid` and fall back to an empty read-only tmpfs at `/proc` only for
# that mount error, so host PIDs and outer `/proc` stay hidden and descendants are reaped.
proc=(--proc /proc)
if ! proc_err=$(LC_ALL=C "$bwrap" --unshare-user --unshare-pid --proc /proc --clearenv --setenv PATH /usr/bin \
	--ro-bind /nix/store /nix/store --ro-bind "$root/usr" /usr --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
	-- bash -c true 2>&1 7>&-); then
	case "$proc_err" in
	*"Can't mount proc on /proc: Operation not permitted"* | *"Can't mount proc on /proc: Permission denied"*)
		proc=(--tmpfs /proc --remount-ro /proc)
		;;
	*)
		printf '%s\n' "$proc_err" >&2
		exit 1
		;;
	esac
fi
libraries=$roots/${root##*/}.ld.so.cache
if [ ! -e "$libraries" ]; then
	{
		flock 6
		if [ ! -e "$libraries" ]; then
			new=$(mktemp "$libraries.XXXXXX")
			trap 'rm -f "$new"' EXIT
			"$bwrap" --unshare-all --die-with-parent --clearenv --setenv PATH /usr/bin --ro-bind /nix/store /nix/store \
				--ro-bind "$root/usr" /usr --symlink usr/lib /lib --symlink usr/lib64 /lib64 "${proc[@]}" --dev /dev --tmpfs /tmp \
				bash -c "ldconfig -C /tmp/cache -f /dev/null $loader_dir && cat /tmp/cache" >"$new" 6>&- 7>&-
			# It never replaces one, as another `bwrap` may be binding that. A checkout from before the lock may be first.
			ln -T "$new" "$libraries" 2>/dev/null || [ -e "$libraries" ]
			rm "$new"
			trap - EXIT
		fi
	} 6>"$libraries.lock"
fi

exec "$bwrap" --unshare-user --unshare-ipc --unshare-pid --unshare-uts --unshare-cgroup-try --die-with-parent --new-session \
	"${lock_fd[@]}" \
	--clearenv --setenv PATH /usr/bin --setenv HOME /home/build --setenv USER build --setenv LANG C.UTF-8 --setenv TERM dumb \
	--setenv RATTLE_COMMIT "$RATTLE_COMMIT" \
	--ro-bind /nix/store /nix/store --tmpfs "$glibc/etc" --ro-bind "$libraries" "$glibc/etc/ld.so.cache" \
	--ro-bind "$root/usr" /usr \
	--symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
	--ro-bind-data 8 /etc/passwd --ro-bind-data 9 /etc/hosts --ro-bind "$(realpath /etc/resolv.conf)" /etc/resolv.conf \
	"${proc[@]}" --dev /dev --tmpfs /tmp \
	"${certificates[@]}" "${home[@]}" "${checkout[@]}" "${ours[@]}" "${folders[@]}" "${network[@]}" --chdir /rattle/rattle \
	-- "$@" \
	8<<<"build:x:$(id -u):$(id -g)::/home/build:/bin/bash" 9<<<"127.0.0.1 localhost"
