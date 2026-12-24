#!/usr/bin/env bash
# Fetches the TypeScript of the moq that `rattle/moq_auth` and `rattle/moq_mux_core` port into `.tmp`, and the one package that
# it needs from npm.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(sed -n 's/^commit=//p' parity/auth/fetch.sh)
zod=4.6.7
js=.tmp/js
if [ "$(cat "$js/pin" 2>/dev/null)" = "$commit $zod" ]; then exit; fi
rm -rf "$js"
mkdir -p "$js/node_modules/@moq" "$js/node_modules/zod"
git init -q "$js/moq"
git -C "$js/moq" fetch -q --depth 1 --filter=blob:none https://github.com/moq-dev/moq "$commit"
git -C "$js/moq" sparse-checkout set js/auth js/clock js/hang js/net
git -C "$js/moq" checkout -q FETCH_HEAD
# As moq's own lockfile has it.
integrity=$(sed -n "s/^    \"zod\": \[\"zod@$zod\", .*\"sha512-\(.*\)\"\],\$/\1/p" "$js/moq/bun.lock")
curl -fsSL "https://registry.npmjs.org/zod/-/zod-$zod.tgz" -o "$js/zod.tgz"
test "$(openssl dgst -sha512 -binary "$js/zod.tgz" | base64 -w0)" = "$integrity"
tar -xzf "$js/zod.tgz" -C "$js/node_modules/zod" --strip-components=1
for it in clock net; do ln -s "../../moq/js/$it" "$js/node_modules/@moq/$it"; done
echo "$commit $zod" >"$js/pin"
