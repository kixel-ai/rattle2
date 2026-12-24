#!/usr/bin/env bash
# simd_bench.sh sim | bench [TRIALS] | perf [TRIALS] [NAME...] | wasm [TRIALS] [NAME...]
#
# Compares the kernels on lanes with hand-written Rust, and with themselves on other registers: SSE2, AVX2 with and without FMA, and
# none, which is `--cfg mir2rs_scalar` with and without AVX2 for LLVM's own use. `sim` counts instructions, which swole does only on x86-64.
# `bench` times each in turn, 5 times or as often as asked, and prints the median and the range. On aarch64 the sets are NEON and
# none. `wasm` compares `simd128` and none in wasmtime: swole can't run a wasm module, so perf counts what more runs of a kernel add
# to the instructions and cycles of the whole process. `perf` counts the same of the native kernels, and on AMD also the loads
# that couldn't be forwarded from the stores before them. Cycles count only our own process, so they need a less quiet host.
# Names pick the kernels that start with them.
set -euo pipefail

cd "$(dirname "$0")/../.."
mode=${1:-}
trials=${2:-5}
case $mode in
sim) trials=1 ;;
bench | perf | wasm) ;;
*)
	sed -n '2,11p' "$0" >&2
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
	# `mul_add` calls libm for each lane without it.
	sets+=(avx2+fma)
	flags["avx2+fma"]="-Ctarget-feature=+avx2,+fma"
fi
one() {
	# Each has its own target folder, so a trial builds nothing.
	RUSTFLAGS=$2 CARGO_TARGET_DIR=$PWD/.tmp/target-simd-bench/$1 "${@:3}" >"$out/$1.log" 2>&1 || { cat "$out/$1.log" >&2 && exit 1; }
}
if [ "$mode" = perf ] || [ "$mode" = wasm ]; then
	RUSTFLAGS='' python3 -I - "$mode" "$trials" "${@:3}" <<'PY'
import json, os, platform, statistics, subprocess, sys

IS_WASM = sys.argv[1] == "wasm"
SETS = {"base": "", "none": "--cfg mir2rs_scalar"}
if IS_WASM:
    SETS = {"simd128": "-Ctarget-feature=+simd128", "none": "--cfg mir2rs_scalar"}
elif platform.machine() == "x86_64":
    SETS |= {"avx2": "-Ctarget-feature=+avx2", "none+avx2": "--cfg mir2rs_scalar -Ctarget-feature=+avx2"}
EVENTS = {"instructions": "instructions:u", "cycles": "cycles:u"}
if "AuthenticAMD" in open("/proc/cpuinfo").read():
    EVENTS["blocked loads"] = "ls_bad_status2.stli_other:u"
RUNS = 100_000
KERNELS = {
    "transform": "satd_port satd_strip_port satd_macroblock_port satd_kodecs satd_kodecs_scalar forward_port forward_strip_port forward_kodecs_scalar quant_port quant_strip_port quant_kodecs_scalar transform_port transform_strip_port transform_kodecs",
    "wire": "varints_port[100] varints_port[95] varints_port[50] varints_by_hand[100] varints_by_hand[95] varints_by_hand[50] mask_port[1200B] mask_tungstenite[1200B]",
}
KERNELS = {bench: [it for it in names.split() if it.startswith(tuple(sys.argv[3:]) or "")] for bench, names in KERNELS.items()}

def build(name):
    env = os.environ | {"RUSTFLAGS": SETS[name], "CARGO_TARGET_DIR": f"{os.getcwd()}/.tmp/target-simd-bench/{name}{'-wasm' * IS_WASM}"}
    command = f"cargo bench -p h264_transform -p wire_simd --benches --no-run --message-format json {'--target wasm32-wasip1' * IS_WASM}"
    lines = subprocess.run(command.split(), env=env, check=True, stdout=subprocess.PIPE, text=True).stdout.splitlines()
    built = [it for it in map(json.loads, lines) if it.get("executable") and it["target"]["kind"] == ["bench"]]
    if not IS_WASM:
        return {it["target"]["name"]: [it["executable"]] for it in built}
    # Ahead of time, or the first run of each would count wasmtime's compiler too.
    for it in built:
        subprocess.run(["wasmtime", "compile", it["executable"], "-o", it["executable"] + ".compiled"], check=True)
    run = ["wasmtime", "run", "--allow-precompiled"]
    return {it["target"]["name"]: [*run, it["executable"] + ".compiled"] for it in built}

def count(program, kernel, runs):
    command = ["perf", "stat", "-x", ",", "-e", ",".join(EVENTS.values()), *program, kernel, str(runs)]
    found = subprocess.run(command, check=True, stderr=subprocess.PIPE, text=True).stderr
    return [int(line.split(",")[0]) for line in found.splitlines() if ":u" in line]

programs = {name: build(name) for name in SETS}
found = {}
for _ in range(int(sys.argv[2])):
    for bench, kernels in KERNELS.items():
        for kernel in kernels:
            for name in SETS:
                few, many = (count(programs[name][bench], kernel, runs) for runs in (RUNS, 2 * RUNS))
                found.setdefault((kernel, name), []).append([(b - a) / RUNS for a, b in zip(few, many)])
print("| per run, median (range) | " + " | ".join(f"{name}, {what}" for what in EVENTS for name in SETS) + " |")
print("|---|" + "---:|" * len(EVENTS) * len(SETS))
for kernel in sum(KERNELS.values(), []):
    cells = []
    for what in range(len(EVENTS)):
        for name in SETS:
            each = [it[what] for it in found[kernel, name]]
            cells.append(f"{statistics.median(each):,.0f} ({min(each):,.0f} to {max(each):,.0f})")
    print("| " + " | ".join([kernel, *cells]) + " |")
PY
	exit
fi
crates=(-p h264_transform -p wire_simd -p kernels -p loudness --benches)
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
