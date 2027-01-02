#!/usr/bin/env bash
set -euo pipefail
ssh -S none "$1" "${@:2}"
