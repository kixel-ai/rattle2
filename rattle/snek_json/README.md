# JSON in native Rattle

<!-- proven -->
| Claim | How we know |
|---|---|
| The `snek_json` library is memory safe, cannot panic, terminates (`#![total]`), and makes no system calls. Allocation can abort on exhaustion. | **Proven** by Rattle for 64-bit MIR with [the crate-wide totality and panic ban](src/lib.rt) and [the effect limit](specs/Allows.antt). [The regression proof](proofs/Guarantee.antt) locks the allowance list, the parse entry point’s panic ban, and totality on `Value::parse`, `Reader::read`, `Value::member`, `Value::encode`, and `Writer::write`. |
| Pre-`opt` LLVM IR matches Rattle MIR for `linux-x64` and `wasm32` | **Validated** by SMT (`mir2llvm-tv`) in [coverage.toml](../../mir2llvm-tv/coverage.toml) |
| RFC 8259 behavior, compact control escapes (`\b`, `\f`, `\n`, `\r`, `\t`), decimal round trips, Unicode decoding, error locations and deep nesting | **Tested** against [serde_json and independent cases](../../generated/snek_json/tests/differential.rs) in the generated Rust and in [Rattle's own binary tests](src/test.rt) |
<!-- /proven -->

[Reader](src/read.rt) borrows a byte slice and returns one event at a time. Read through `Ok(None)` to check the entire document. Offsets are zero-based bytes and one-based lines and byte columns. Unescaped text borrows the input. Escaped strings own their decoded UTF-8. Integers use signed or unsigned 64-bit values when possible. Negative zero, decimal fractions, exponents and larger integers use binary64. Nonfinite results and unpaired surrogates are errors.

[Value](src/codec.rt) keeps the same events in a flat vector. A second vector locates the end of each subtree. `member` returns the last matching key's value index and iteration preserves all occurrences. Typed decoders that reject duplicate or unknown fields must check keys while iterating the object. No tree walk or drop depends on the native stack depth.

[Writer](src/write.rt) checks the same grammar when given events by a caller, emitting compact two-byte RFC 8259 escapes (`\b`, `\f`, `\n`, `\r`, `\t`) for standard control characters and `\u00xx` for other bytes below `0x20`. Drain chunks with `take` and require `finish` to succeed before committing the output. Reader and writer have separate, explicit byte and nesting limits. A reader bounds its input and a writer bounds all bytes across drains. The nesting limit counts open containers, so zero still permits scalars.

The [test program](src/main.rt) exports only byte drivers to Rust. The [recorded cases](mir/cases.txt) compare the translated code with Rattle's interpreter. Neither comparison proves format conformance. No Rust consumer switches parsers here.

## Compiler package benchmark

Generate the pinned compiler package and run [the Swole benchmark](../../generated/snek_json/benches/compiler.rs) on x86-64 Linux.

```sh
nix develop --command quest gate just packages .tmp/compiler-packages
SNEK_COMPILER_JSON="$PWD/.tmp/compiler-packages/rattle.hosted.json" nix develop .#bench --command quest gate swole bench -- -p snek_json --bench compiler
```

To measure the native `mir2llvm` build of `snek_json::scan` on the same package (baseline x86-64 and `x86-64-v3`):

```sh
cargo build --release -p mir2llvm --example emit
nix develop .#llvm --command bash -euo pipefail -c '
  EMIT="${CARGO_TARGET_DIR:-target}/release/examples/emit"
  OUT=.tmp/snek_json_bench
  mkdir -p "$OUT"
  cat > "$OUT/driver.c" <<'\''EOF'\''
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
typedef struct { const uint8_t *ptr; size_t len; } Slice;
extern uint64_t snek_json_scan(const Slice *input);
static double now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec * 1e3 + (double)ts.tv_nsec * 1e-6;
}
static int cmp_d(const void *a, const void *b) {
    double da = *(const double *)a, db = *(const double *)b;
    return (da > db) - (da < db);
}
int main(int argc, char **argv) {
    int runs = argc > 2 ? atoi(argv[2]) : 10;
    FILE *f = fopen(argv[1], "rb");
    fseek(f, 0, SEEK_END); long sz = ftell(f); fseek(f, 0, SEEK_SET);
    uint8_t *buf = malloc((size_t)sz);
    if (!buf || fread(buf, 1, (size_t)sz, f) != (size_t)sz) return 1;
    fclose(f);
    Slice s = { buf, (size_t)sz };
    uint64_t expected = snek_json_scan(&s);
    if (expected == 0) return 1;
    double times[64];
    for (int i = 0; i < runs; i++) {
        double t0 = now_ms(); uint64_t n = snek_json_scan(&s); double t1 = now_ms();
        if (n != expected) return 1;
        times[i] = t1 - t0;
    }
    qsort(times, (size_t)runs, sizeof(double), cmp_d);
    double med = runs % 2 ? times[runs / 2] : 0.5 * (times[runs / 2 - 1] + times[runs / 2]);
    printf("events=%llu min=%.1fms median=%.1fms max=%.1fms\n",
           (unsigned long long)expected, times[0], med, times[runs - 1]);
    free(buf);
    return 0;
}
EOF
  clang -O2 -std=c23 -fPIC -ffunction-sections -fno-stack-protector -c mir2llvm/src/runtime.c -o "$OUT/runtime.o"
  for variant in baseline x86-64-v3; do
    if [ "$variant" = baseline ]; then
      "$EMIT" rattle/snek_json --facts all --export snek_json::scan > "$OUT/$variant.ll"
      llc_cpu=()
    else
      "$EMIT" rattle/snek_json --facts all --cpu x86-64-v3 --export snek_json::scan > "$OUT/$variant.ll"
      llc_cpu=(-mcpu=x86-64-v3)
    fi
    opt -passes="default<O3>" "$OUT/$variant.ll" -o "$OUT/$variant.bc"
    llc -O3 -filetype=obj -relocation-model=pic -function-sections -data-sections "${llc_cpu[@]}" "$OUT/$variant.bc" -o "$OUT/$variant.o"
    clang -O3 "$OUT/driver.c" "$OUT/$variant.o" "$OUT/runtime.o" -lm -o "$OUT/bench-$variant"
    taskset -c 0 "$OUT/bench-$variant" .tmp/compiler-packages/rattle.hosted.json 10
  done
'
```

All readers decode a complete in-memory document without building a DOM and produce the same 39,777,098 events on the 167,163,357-byte `rattle.hosted.json` (SHA-256 `c1e73d2642b2192421aeb97717d4860b11ed186e67105ebe9580306598277a0f`), including object keys and both delimiters of every container. Measured on a shared Intel Core Ultra 7 270K Plus running x86-64 Linux (tested observations, not proofs):

| Reader | Time (median / Swole user) | Throughput | Notes |
|---|---:|---:|---|
| `snek_json::scan` (`mir2llvm`, baseline x86-64, `-O3`, `--facts all`) | **209.2 ms** (208.6–210.1 ms, 10 runs, `taskset -c 0`) | 762.1 MiB/s | Direct native LLVM object + `runtime.c` |
| `snek_json::scan` (`mir2llvm`, `x86-64-v3`, `-O3`, `--facts all`) | **211.5 ms** (210.8–212.2 ms, 10 runs, `taskset -c 0`) | 753.8 MiB/s | Direct native LLVM object + `runtime.c` |
| `serde_json` (`float_roundtrip`, Swole `serde_json_events`) | **264.0 ms** (263.1–265.4 ms) | 603.8 MiB/s | 5.76B user instructions, 1.42B cycles |
| `snek_json::scan` (`mir2rs` generated Rust, Swole `rattle`) | **530.2 ms** (528.6–531.1 ms) | 300.7 MiB/s | 8.98B user instructions, 3.06B cycles |
