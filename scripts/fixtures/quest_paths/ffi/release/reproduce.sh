#!/usr/bin/env bash
set -euo pipefail
nix develop .#kotlin --command rattle/snek.sh ffi pack "$@" --out .tmp/packed
