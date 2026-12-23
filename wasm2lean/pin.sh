# shellcheck shell=bash disable=SC2034
# The wasm2lean that proves things about our modules, and the Lean that it asks for.
WASM2LEAN_COMMIT=2a22daf419e1c48c4f715fda6a13b3e2615971d2
LEAN_VERSION=4.37.1
LEAN_SHA256=dd354d8f12414de3ca9c53290c70c38f4272bd6d6c9b659da24fd3438873bea1
WASM2LEAN_CACHE=${XDG_CACHE_HOME:-$HOME/.cache}/rattle2/wasm2lean-$WASM2LEAN_COMMIT-$LEAN_VERSION
