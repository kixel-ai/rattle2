#!/usr/bin/env bash
# Runs in the sandbox, with the network, and downloads all that building AnTT and the compiler takes.
set -euo pipefail

cd /rattle/antt
rustup toolchain install
rustup target add x86_64-unknown-linux-musl
cargo fetch --locked
