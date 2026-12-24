#!/usr/bin/env bash
# native.sh: ns of user CPU for each native scan, from what more runs add; median and range of 5 interleaved trials
set -euo pipefail
exec rattle/sandbox.sh --offline --read-proofs bash -c '
TIMEFORMAT=%U
for trial in 1 2 3 4 5; do for size in "21 100000000" "1197 20000000" "29997 1000000"; do for by in asm simd; do
  set -- $size
  few=$( { time /proofs/start_code_asm $by $1 1; } 2>&1 ); many=$( { time /proofs/start_code_asm $by $1 $2; } 2>&1 )
  echo "$by $(($1+3)) $2 $few $many"
done; done; done'
