# shellcheck shell=bash
# lib.sh
#
# What apt/publish.sh and rpm/publish.sh share. They source it, and run in `nix develop .#repos`.

die() {
	echo "error: $*" >&2
	exit 1
}

work=$(mktemp -d)
cleanup() {
	# It would outlive this script, with the key in its memory.
	if [ -d "$work/gnupg" ]; then gpgconf --homedir "$work/gnupg" --kill all || true; fi
	rm -rf "$work"
}
trap cleanup EXIT

# None of the remotes that a developer has.
export RCLONE_CONFIG=/dev/null

# use_r2 DEST: lets rclone read and write DEST, if that is a bucket `r2:NAME`. The tests give a folder.
use_r2() {
	case $1 in r2:*) ;; *) return 0 ;; esac
	export RCLONE_CONFIG_R2_TYPE=s3 RCLONE_CONFIG_R2_PROVIDER=Cloudflare RCLONE_CONFIG_R2_ACL=private
	export RCLONE_CONFIG_R2_ENDPOINT="https://${R2_ACCOUNT_ID:?}.r2.cloudflarestorage.com"
	export RCLONE_CONFIG_R2_ACCESS_KEY_ID="${R2_ACCESS_KEY_ID:?}"
	export RCLONE_CONFIG_R2_SECRET_ACCESS_KEY="${R2_SECRET_ACCESS_KEY:?}"
	# The token can't create buckets, which rclone would otherwise try.
	export RCLONE_CONFIG_R2_NO_CHECK_BUCKET=true
}

# import_key: takes SIGNING_KEY, whose fingerprint is then in `key`. A second secret key there would leave open which one signs.
import_key() {
	: "${SIGNING_KEY:?}" "${SIGNING_PASSWORD:?}"
	export GNUPGHOME=$work/gnupg
	mkdir -m 700 "$GNUPGHOME"
	# In a file, as all users of this host can read the arguments of a process.
	(umask 077 && printf '%s' "$SIGNING_PASSWORD" >"$GNUPGHOME/passphrase")
	gpg --batch --quiet --import <<<"$SIGNING_KEY"
	local keys
	keys=$(gpg --batch --list-secret-keys --with-colons | awk -F: '$1 == "sec" { wanted = 1 } $1 == "fpr" && wanted { print $10; wanted = 0 }')
	[ "$(grep -c . <<<"$keys")" = 1 ] || die "SIGNING_KEY has to have exactly one secret key, and has: ${keys//$'\n'/ }"
	key=$keys
}

# sign ARGUMENT...: `gpg` with that key.
sign() {
	gpg --batch --yes --pinentry-mode loopback --passphrase-file "$GNUPGHOME/passphrase" --local-user "$key" "$@"
}

# add FOLDER DEST: uploads files whose names keep their bytes forever. It fails, and replaces nothing, if DEST has other bytes for one.
add() { rclone copy --checksum --immutable "$1" "$2"; }

# replace FOLDER DEST INDEX: makes DEST the same as FOLDER. The files that match INDEX have the hashes of all others, so they come after
# those, and before what they no longer name is deleted. A client with an INDEX from before, which may be 5 minutes old in a cache, can
# find other files than it names. It refuses them, and works once it gets the new INDEX.
replace() {
	rclone copy --checksum --exclude "$3" "$1" "$2"
	rclone sync --checksum --delete-after "$1" "$2"
}
