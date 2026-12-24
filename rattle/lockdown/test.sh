#!/usr/bin/env bash
# Proves rattle/lockdown and its probe, and lets Linux refuse what the probe tries, in a sandbox with a network of its own.
# It fails where Linux has no Landlock.
set -euo pipefail

cd "$(dirname "$0")/../.."
rattle/snek.sh prove --executable rattle/lockdown rattle/lockdown/probe
rattle/sandbox.sh --offline --read-proofs python3 -I /ours/lockdown/test.py /proofs/probe
