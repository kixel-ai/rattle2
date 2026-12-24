#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_json` ports into `.tmp`, and the packages that its TypeScript needs from npm.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.json)
moq=.tmp/json/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf .tmp/json
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
modules=.tmp/json/node_modules
packages="pako@3.0.3"
if [ "$(cat "$modules/pin" 2>/dev/null)" != "$packages" ]; then
	rm -rf "$modules"
	mkdir -p "$modules/@moq"
	for package in $packages; do
		name=${package%@*}
		# As moq's own lockfile has it.
		integrity=$(sed -n "s/^    \"$name\": \[\"$package\", .*\"sha512-\(.*\)\"\],\$/\1/p" "$moq/bun.lock")
		curl -fsSL "https://registry.npmjs.org/$name/-/${package/@/-}.tgz" -o ".tmp/json/$name.tgz"
		digest=$(sha512sum ".tmp/json/$name.tgz" | head -c 128 | sed 's/../\\x&/g')
		test "$(printf %b "$digest" | base64 -w0)" = "$integrity"
		mkdir "$modules/$name"
		tar -xzf ".tmp/json/$name.tgz" -C "$modules/$name" --strip-components=1
	done
	for it in clock net signals; do ln -s "../../moq/js/$it" "$modules/@moq/$it"; done
	echo "$packages" >"$modules/pin"
fi
