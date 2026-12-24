#!/usr/bin/env bash
# npm.sh NAME PACKAGE...
#
# Gets the packages that moq's TypeScript needs from npm, beside the moq that `snek upstream parity/NAME` gets into `.tmp`. Each
# is the version that moq's own lockfile has, and has its hash.
set -euo pipefail

cd "$(dirname "$0")/.."
folder=.tmp/$1
shift
moq=$folder/moq
modules=$folder/node_modules
wanted=$(
	sha256sum "$moq/bun.lock" "$0"
	echo "$@"
)
if [ "$(cat "$modules/pin" 2>/dev/null)" = "$wanted" ]; then exit; fi
rm -rf "$modules"
mkdir -p "$modules/@moq"
for name in "$@"; do
	read -r version integrity < <(sed -n "s/^    \"$name\": \[\"$name@\([^\"]*\)\", .*\"sha512-\(.*\)\"\],\$/\1 \2/p" "$moq/bun.lock")
	curl -fsSL "https://registry.npmjs.org/$name/-/$name-$version.tgz" -o "$folder/$name.tgz"
	sha512sum --check --quiet <<<"$(base64 -d <<<"$integrity" | od -An -v -tx1 | tr -d ' \n')  $folder/$name.tgz"
	mkdir "$modules/$name"
	tar -xzf "$folder/$name.tgz" -C "$modules/$name" --strip-components=1
done
for it in "$moq"/js/*/; do ln -s "../../moq/js/$(basename "$it")" "$modules/@moq/"; done
echo "$wanted" >"$modules/pin"
