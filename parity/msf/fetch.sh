#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_msf` ports into `.tmp`, and adds our `moq-mux` folder to its crate of that name, so that our
# cases can call what is private to it. It also gets the packages that moq's TypeScript needs from npm.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.msf)
moq=.tmp/msf/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf .tmp/msf
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
mux=$moq/rs/moq-mux/src
if ! grep -q "mod msf_open;" "$mux/lib.rs"; then
	# Its tests alone use it from there.
	sed -i '/^#\[cfg(test)\]$/{N;s/^#\[cfg(test)\]\n\(pub(crate) use consumer::from_msf;\)$/\1/}' "$mux/catalog/msf/mod.rs"
	cat >>"$mux/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/msf/moq-mux/open.rs"]
		#[allow(missing_docs)]
		pub mod msf_open;
	RUST
fi
modules=.tmp/msf/node_modules
packages="zod@4.6.7 pako@3.0.3"
if [ "$(cat "$modules/pin" 2>/dev/null)" != "$packages" ]; then
	rm -rf "$modules"
	mkdir -p "$modules/@moq"
	for package in $packages; do
		name=${package%@*}
		# As moq's own lockfile has it.
		integrity=$(sed -n "s/^    \"$name\": \[\"$package\", .*\"sha512-\(.*\)\"\],\$/\1/p" "$moq/bun.lock")
		curl -fsSL "https://registry.npmjs.org/$name/-/${package/@/-}.tgz" -o ".tmp/msf/$name.tgz"
		test "$(openssl dgst -sha512 -binary ".tmp/msf/$name.tgz" | base64 -w0)" = "$integrity"
		mkdir "$modules/$name"
		tar -xzf ".tmp/msf/$name.tgz" -C "$modules/$name" --strip-components=1
	done
	for it in clock hang json msf net signals; do ln -s "../../moq/js/$it" "$modules/@moq/$it"; done
	echo "$packages" >"$modules/pin"
fi
