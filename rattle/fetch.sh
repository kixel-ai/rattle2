#!/usr/bin/env bash
# Runs in the sandbox, with the network, and downloads all that building AnTT and the compiler takes.
set -euo pipefail

cd /rattle/antt
# Builds share the home folder, and Rustup fails if two of them install at once.
exec 9>~/fetch.lock
flock 9
rustup toolchain install
rustup target add "$(uname -m)-unknown-linux-musl"
cargo fetch --locked
