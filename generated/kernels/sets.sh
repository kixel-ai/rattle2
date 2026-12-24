#!/usr/bin/env bash
# sets.sh sim|bench FILTER... : the kernels' benchmark, built for three CPUs
set -euo pipefail
mode=$1
declare -A flags=([sse2]="" [avx2]="-Ctarget-feature=+avx2" [fma]="-Ctarget-feature=+avx2,+fma")
jobs=()
for it in sse2 avx2 fma; do
  RUSTFLAGS=${flags[$it]} CARGO_TARGET_DIR=$PWD/.tmp/target-sets/$it cargo bench -p kernels --benches --no-run >.tmp/survey/build.$it 2>&1 & jobs+=("$!")
done
for job in "${jobs[@]}"; do wait "$job" || { tail -n 40 .tmp/survey/build.*; exit 1; }; done
for it in sse2 avx2 fma; do
  RUSTFLAGS=${flags[$it]} CARGO_TARGET_DIR=$PWD/.tmp/target-sets/$it swole "$mode" --out ".tmp/survey/$mode.$it.json" -- -p kernels --benches >".tmp/survey/$mode.$it.txt" 2>&1 || { cat ".tmp/survey/$mode.$it.txt"; exit 1; }
done
python3 -I - "$mode" <<'P'
import json,sys
mode=sys.argv[1]; key={"sim":"instructions ","bench":"time "}[mode]; t={}
for it in ("sse2","avx2","fma"):
    for s in json.load(open(f".tmp/survey/{mode}.{it}.json"))["samples"]:
        for n,m in s["metrics"].items():
            t.setdefault(n.rsplit("::",1)[1],{})[it]=next(v["value"] for k,v in m.items() if k.startswith(key))
for n,b in t.items(): print(f"{n:32}", *(f"{b[i]:12,.1f}" for i in ("sse2","avx2","fma")))
P
