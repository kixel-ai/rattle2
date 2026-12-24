#!/usr/bin/env bash
# library.sh CARGO_ARGUMENTS...
#
# Runs `cargo build` and prints the path of the shared library that it made, as Cargo itself says it. Its name ends in `.so` on
# Linux, `.dylib` on a Mac and `.wasm` for WebAssembly.
set -euo pipefail

cargo build --message-format=json-render-diagnostics "$@" |
	jq -ers '[.[] | select(.reason == "compiler-artifact" and (.target.crate_types | index("cdylib")))
		| .filenames[] | select(endswith(".so") or endswith(".dylib") or endswith(".wasm"))]
		| if length == 1 then .[0] else error("Cargo made \(length) shared libraries") end'
