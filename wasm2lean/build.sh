#!/usr/bin/env bash
# build.sh CHECKOUT LEAF OUT
#
# Compiles wasm2lean/LEAF of a checkout to OUT/LEAF.wasm. The module has the names of the sources in its panics, and Cargo
# gives a crate another hash on another host. So this has rustc compile it by relative paths, and any host and checkout
# gives the same bytes.
set -euo pipefail

checkout=$1 leaf=$2 out=$3
mkdir -p "$out/leaf"
out=$(cd "$out" && pwd)
# Without the build cache, which names folders in its own way.
unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC_WRAPPER CARGO_BUILD_RUSTFLAGS CARGO_ENCODED_RUSTFLAGS RUSTFLAGS
PATH=$(tr : '\n' <<<"$PATH" | grep -v /mbx/ | paste -sd:)
cd "$checkout"
cargo run -q --locked -p mir2rs -- "wasm2lean/$leaf/mir2rs.toml" "$out/leaf"
cp "wasm2lean/$leaf/module.rs" rust-toolchain.toml "$out"
cd "$out"
compile() {
	rustc --edition 2024 --target wasm32-unknown-unknown -C opt-level=3 -C codegen-units=1 -C panic=abort --cap-lints allow "$@"
}
compile --crate-type rlib --crate-name leaf -o libleaf.rlib leaf/lib.rs
compile --crate-type cdylib --crate-name module -C lto=fat -C strip=symbols --extern leaf=libleaf.rlib -o "$leaf.wasm" module.rs
