#!/usr/bin/env bash
# upload.sh FOLDER
#
# Puts each bundle that bundle.py wrote to this folder in the store of the MIR, as `tools-SHA256.tar.zst`. It never replaces one. The
# store is that of SNEK_R2_ENDPOINT, SNEK_R2_BUCKET, SNEK_R2_ACCESS_KEY_ID and SNEK_R2_SECRET_ACCESS_KEY, as for `snek upload`.
set -euo pipefail

: "${SNEK_R2_ENDPOINT:?}" "${SNEK_R2_BUCKET:?}" "${SNEK_R2_ACCESS_KEY_ID:?}" "${SNEK_R2_SECRET_ACCESS_KEY:?}"
cd "$1"
shopt -s failglob
bundles=(tools-*-*.tar.zst)
[ "${#bundles[@]}" = 4 ] || { echo "error: there are ${#bundles[@]} bundles and not 4" >&2 && exit 1; }
# All before the first goes anywhere.
for bundle in "${bundles[@]}"; do
	name=${bundle%.tar.zst}
	hash=${name##*-} platform=${name#tools-}
	platform=${platform%-*}
	echo "$hash  $bundle" | sha256sum --check --quiet
	grep -qxF "sha256 = \"$hash\"" "$platform.toml" || { echo "error: $platform.toml has another hash" >&2 && exit 1; }
done
for bundle in "${bundles[@]}"; do
	name=${bundle%.tar.zst}
	hash=${name##*-}
	# The credentials go through a pipe, where no list of processes has them.
	status=$(curl --disable --silent --show-error --proto '=https' --aws-sigv4 'aws:amz:auto:s3' --config - \
		--header 'If-None-Match: *' --header "x-amz-content-sha256: $hash" --output /dev/null --write-out '%{http_code}' \
		--upload-file "$bundle" "${SNEK_R2_ENDPOINT%/}/$SNEK_R2_BUCKET/tools-$hash.tar.zst" \
		< <(printf 'user = "%s:%s"\n' "$SNEK_R2_ACCESS_KEY_ID" "$SNEK_R2_SECRET_ACCESS_KEY"))
	case $status in
	200) echo "uploaded tools-$hash.tar.zst" ;;
	412) echo "tools-$hash.tar.zst is there already" ;;
	*) echo "error: PUT tools-$hash.tar.zst returned HTTP $status" >&2 && exit 1 ;;
	esac
done
