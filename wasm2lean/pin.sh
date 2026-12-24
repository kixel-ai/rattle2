# shellcheck shell=bash disable=SC2034
# The wasm2lean that proves things about our modules, and the Lean that it asks for.
WASM2LEAN_COMMIT=2a22daf419e1c48c4f715fda6a13b3e2615971d2
LEAN_VERSION=4.37.1
case $(uname -m) in
x86_64)
	LEAN_NAME=lean-$LEAN_VERSION-linux
	LEAN_SHA256=dd354d8f12414de3ca9c53290c70c38f4272bd6d6c9b659da24fd3438873bea1
	;;
aarch64)
	LEAN_NAME=lean-$LEAN_VERSION-linux_aarch64
	LEAN_SHA256=58a922df91f3ffb084639f0cacc2cf370716c520a41d26c2a4da7e22fc31078f
	;;
*)
	echo "error: no Lean is pinned for $(uname -m)" >&2
	exit 1
	;;
esac
WASM2LEAN_CACHE=${XDG_CACHE_HOME:-$HOME/.cache}/rattle2/wasm2lean-$WASM2LEAN_COMMIT-$LEAN_VERSION
