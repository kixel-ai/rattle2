#!/usr/bin/env bash
# Downloads the streams of ITU-T H.264.1 that the decoder of the kodecs that `rattle/kodecs_h264` ports is tested with. `snek
# upstream parity/kodecs_syntax` gets that kodecs into `.tmp`.
set -euo pipefail

cd "$(dirname "$0")/../.."
kodecs=.tmp/kodecs_syntax/kodecs
# kodecs checks the hash of each, and keeps them for its own tests.
(cd "$kodecs" && grep '^h264-' inputs.txt | nix develop --command just fetch -)
python3 -I parity/kodecs_syntax/streams.py "$kodecs" "${XDG_CACHE_HOME:-$HOME/.cache}/kodecs"
