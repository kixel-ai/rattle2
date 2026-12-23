#!/usr/bin/env bash
# simd_bench.sh sim | bench [TRIALS]
#
# Compares the kernels on lanes with hand-written Rust, and with themselves on other registers: SSE2, AVX2 and none, which is
# `--cfg mir2rs_scalar` with and without AVX2 for LLVM's own use. `sim` counts instructions, which swole does only on x86-64.
# `bench` times each in turn, 5 times or as often as asked, and prints the median and the range. On aarch64 the sets are NEON and
# none.
set -euo pipefail

cd "$(dirname "$0")/../.."
mode=${1:-}
trials=${2:-5}
case $mode in
sim) trials=1 ;;
bench) ;;
*)
	sed -n '2,7p' "$0" >&2
	exit 2
	;;
esac
out=$PWD/.tmp/simd-bench
rm -rf "$out"
mkdir -p "$out"

declare -A flags=([base]="" [none]="--cfg mir2rs_scalar")
sets=(base none)
if [ "$(uname -m)" = x86_64 ]; then
	sets+=(avx2 none+avx2)
	flags["avx2"]="-Ctarget-feature=+avx2"
	flags["none+avx2"]="--cfg mir2rs_scalar -Ctarget-feature=+avx2"
fi
one() {
	# Each has its own target folder, so a trial builds nothing.
	RUSTFLAGS=$2 CARGO_TARGET_DIR=$PWD/.tmp/target-simd-bench/$1 "${@:3}" >"$out/$1.log" 2>&1 || { cat "$out/$1.log" >&2 && exit 1; }
}
crates=(-p h264_transform -p wire_simd --benches)
jobs=()
for it in "${sets[@]}"; do
	one "$it" "${flags[$it]}" cargo bench "${crates[@]}" --no-run &
	jobs+=("$!")
done
for job in "${jobs[@]}"; do wait "$job"; done
# One at a time: swole counts on every core, and times on one.
for ((trial = 1; trial <= trials; trial++)); do
	for it in "${sets[@]}"; do
		one "$it" "${flags[$it]}" swole "$mode" --out "$out/$trial.$it.json" -- "${crates[@]}"
	done
done

python3 -I - "$out" "$mode" "$trials" "${sets[@]}" <<'PY'
import json, statistics, sys

out, mode, trials, *sets = sys.argv[1:]
measure = {"sim": "instructions ", "bench": "time "}[mode]
found = {}
for it in sets:
    for trial in range(1, int(trials) + 1):
        for sample in json.load(open(f"{out}/{trial}.{it}.json"))["samples"]:
            for name, metrics in sample["metrics"].items():
                value = next(value["value"] for key, value in metrics.items() if key.startswith(measure))
                found.setdefault(name.rsplit("::", 1)[1], {}).setdefault(it, []).append(value)
show = "{:,.0f}".format if mode == "sim" else "{:.1f}".format
print("| " + " | ".join(["instructions" if mode == "sim" else "ns, median (range)", *sets]) + " |")
print("|---|" + "---:|" * len(sets))
for name, by in found.items():
    cells = [show(statistics.median(by[it])) + (f" ({show(min(by[it]))} to {show(max(by[it]))})" if mode == "bench" else "") for it in sets]
    print("| " + " | ".join([name, *cells]) + " |")
PY
