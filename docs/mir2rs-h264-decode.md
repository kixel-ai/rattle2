# H.264 decode after the Rattle ports

The first port slowed all four streams on this host. From the pre-port
parent to kodecs main, decode time rose **8.5% on BA1, 3.9% on HCAFR4
and 6.1% on 720p**. At 1080p the median fell 1.6%, within the observed
variation. I couldn't reproduce the magnitude in
[#846](https://github.com/kixel-ai/snek/issues/846) or a clear 1080p
regression. Keep whole-export dispatch for speed on this workload.
Test fixed coefficient permutations in kodecs. mir2rs has since fixed the
[shared AVX2 leaf](#3-generated-code). Measure decode again
before recommending leaf dispatch for it.

## Reproduction

I tested [kodecs #951](https://github.com/moq-dev/kodecs/pull/951)'s
whole-access-unit `kodecs` case in
[`kodecs-h264-reference/benches/decode.rs`](https://github.com/moq-dev/kodecs/blob/78a3a50ed1ccb34c5c8db252445b4283b18e1a28/kodecs-h264-reference/benches/decode.rs).
The benchmark source is identical at the four revisions below. Native timings used
`fedora`, Ryzen 9 9950X, Linux 7.3.10-300.fc45.x86_64, one decoder on logical
CPU 10, boost enabled, AVX2/FMA available, and the `78a3a50e` Nix bench shell (`nix develop .#bench`)
with rustc 1.98.1 (`48a229ceaefd4985c50990b14116b6d856af0985`, LLVM 22.1.8).
All four revisions pin snek v0.2.0 (`b8be3f3bb5951f0e482e4121be6db2e2745bc4f5`).

1. In a disposable clone of [kodecs](https://github.com/moq-dev/kodecs), verify
   the two archives and two captures against `inputs/h264-{conformance,clips}.txt`.
   In table order the cases are `BA1_FT_C`, `HCAFR4_HHI_A`,
   `nvenc-camera-baseline-720p` and `nvenc-camera-high-1080p` (299, 10, 60, 60 pictures).
2. In the same shell, check out each revision and save the executable from
   `cargo bench --locked -p kodecs-h264-reference --bench decode --no-run`
   (default bench profile, no extra flags). Also build the series with Swole
   0.3.0's workspace path remap, `-Cdebuginfo=limited -Cstrip=none`.
3. Use Swole 0.3.1's protocol 2. Start a persistent process per build per
   stream with `SWOLE_PROTOCOL=2 SWOLE_TIME=1` and
   `SWOLE_BENCH=kodecs-h264-reference/benches/decode.rs::kodecs[NAME]`.
   Write `1` and a newline, read through `swole sample` (ns), then switch
   builds. Reverse order every round. Discard two warmups, keep eight
   rounds under `quest gate`. Time excludes loading and splitting. Count
   user instructions with a per-process perf event enabled around each
   request through its reply, including the harness.
4. Separately compare SHA-256 of every output in display order (little-endian
   u64 ID, width, height, then cropped I420 per picture) across revisions and
   experiments. All matched with zero decode errors. This checks agreement
   on these inputs only.

Cells give **median ms (min–max) / median million user instructions**
in the final serial run. Each instruction range spans less than 0.37 million.
Treat time differences within overlapping ranges as inconclusive.
`b0d85da2` is `7787a478^`, `78a3a50e` is the pinned main.
Rows marked Swole change only the compiler flags above.

| Build | BA1 | HCAFR4 | 720p | 1080p |
|---|---:|---:|---:|---:|
| `b0d85da2` | 69.0 (68.7–69.5) / 1470.41 | 30.4 (30.3–30.6) / 393.51 | 107.0 (106.6–107.5) / 2229.36 | 303.9 (300.8–308.6) / 5959.79 |
| `7787a478` | 77.2 (76.5–77.5) / 1578.56 | 31.8 (31.7–31.9) / 429.56 | 116.6 (116.0–117.8) / 2363.43 | 320.9 (315.7–326.9) / 6148.90 |
| `ff145dd4` | 74.3 (74.0–74.9) / 1505.11 | 31.2 (31.1–31.4) / 395.54 | 113.8 (113.2–114.7) / 2269.66 | 299.3 (294.4–303.1) / 5654.58 |
| `78a3a50e` | 74.9 (74.2–75.3) / 1505.02 | 31.6 (31.4–31.9) / 395.50 | 113.6 (113.3–114.7) / 2272.11 | 299.1 (295.1–309.9) / 5661.70 |
| Swole `b0d85da2` | 68.4 (68.1–68.8) / 1470.41 | 30.3 (30.3–30.4) / 393.51 | 107.1 (106.6–107.7) / 2229.36 | 308.3 (299.0–339.5) / 5959.79 |
| Swole `7787a478` | 75.9 (75.3–76.3) / 1578.57 | 31.6 (31.5–31.7) / 429.56 | 115.5 (114.9–115.8) / 2363.43 | 324.8 (312.2–330.1) / 6148.90 |
| Swole `ff145dd4` | 74.1 (73.9–74.9) / 1505.11 | 31.3 (31.1–31.4) / 395.54 | 113.7 (113.4–114.8) / 2269.66 | 298.8 (294.4–312.2) / 5654.58 |
| Swole `78a3a50e` | 75.0 (74.3–75.7) / 1505.02 | 31.5 (31.2–31.6) / 395.50 | 115.0 (114.0–115.4) / 2272.11 | 299.4 (293.3–335.2) / 5661.70 |

The first port added 108, 36, 134 and 189 million instructions.
At the second checkpoint all four counts fell. These are snapshots
including intervening commits. The data don't identify a single culprit
commit. The Swole flags alone barely moved instruction counts.

## Where the cycles went

I sampled all four default builds using perf 7.4 (`record -e cycles:u -c 200003`,
six decodes per process). These are disjoint **self** percentages on
`78a3a50e`, including setup in the denominator. Inlined work belongs to its
caller. The rows cover selected symbols, so columns needn't sum to 100%.

| AVX2 functions in generated Rust | BA1 | HCAFR4 | 720p | 1080p |
|---|---:|---:|---:|---:|
| CABAC residual, parse, MVD and Exp-Golomb (18, 930, 12, 309) | 0 | 75.77 | 0 | 18.44 |
| CAVLC residual, block and VLC (337, 23, 22) | 15.70 | 0 | 13.35 | 0 |
| Reconstruct, Factors4 scale/new, Factors8 add, intra predict (926, 347, 346, 350, 105) | 15.91 | 9.92 | 16.31 | 16.14 |
| Inter prediction, partitions, chroma pair, weights and direct motion (2014, 2040, 101, 2432, 2011, 2421) | 6.96 | 0.25 | 9.06 | 10.07 |
| Slice decode and skip (55, 920) | 3.87 | 0.20 | 5.15 | 2.63 |
| Deblock (110) | 34.63 | 1.05 | 31.99 | 28.99 |

For example, CABAC residual alone took 64.49% on HCAFR4. BA1 already
spent 36.44% in deblock before either port. At `7787a478` the BA1
`memmove` share reached 5.21% and fell to 0.93% on main. At `ff145dd4`
BA1 spent 9.16% in Factors4 scale, 4.57% in reconstruct and 3.88% in
slice decode. A hot function can predate a regression.

For an independent check I ran `swole sim` on the four cases and
`swole inspect 'kodecs[BA1_FT_C]'` on main. The reference executable's
linked libraries read `/proc/self/status` at startup, which SwoleSim refused.
I copied the same benchmark to `kodecs-h264-harness` and removed the
foreign decoder imports and cases for simulation only. This build enables
`internals`. Counts were 1,689.46, 396.56, 2,557.82 and 6,280.86 million
simulated instructions. On BA1, `filter_edge`, `deblock`, `reconstruct` and
the i16x8 shift wrapper accounted for 475.46, 274.77, 128.41 and 126.44
million. Keep this build separate from native PMU measurements.

## What each change bought

The same serial run included these temporary builds of kodecs main.
I mounted generated modules directly and rebuilt an unmodified v0.2
control the same way to account for layout changes. The next four
rows each change that control independently. The last three use
current snek. All use the default bench flags.

| Build | BA1 | HCAFR4 | 720p | 1080p |
|---|---:|---:|---:|---:|
| v0.2 control | 76.0 (75.6–77.0) / 1505.02 | 31.8 (31.4–32.0) / 395.50 | 114.8 (114.4–115.9) / 2272.11 | 297.6 (293.5–309.3) / 5661.70 |
| References | 75.2 (74.5–75.8) / 1500.93 | 31.0 (31.0–31.4) / 394.25 | 113.6 (113.3–114.7) / 2266.90 | 299.2 (293.4–300.7) / 5659.79 |
| Average | 75.9 (75.5–76.4) / 1502.93 | 31.5 (31.4–31.8) / 395.53 | 114.8 (114.3–115.3) / 2269.47 | 298.8 (295.6–316.5) / 5657.32 |
| Force inline | 72.6 (72.1–73.4) / 1503.58 | 30.8 (30.7–30.9) / 395.49 | 111.9 (111.1–113.5) / 2270.15 | 299.8 (292.2–305.6) / 5656.15 |
| Fixed scan | 74.6 (74.3–75.2) / 1486.78 | 31.6 (31.5–31.6) / 388.82 | 113.4 (112.6–114.1) / 2247.14 | 297.7 (292.3–303.6) / 5650.22 |
| Current whole | 74.8 (74.5–75.4) / 1506.25 | 31.0 (31.0–31.2) / 396.09 | 112.6 (111.8–113.4) / 2272.77 | 290.6 (286.4–299.6) / 5573.17 |
| Current leaves | 76.6 (76.1–77.6) / 1617.22 | 31.1 (31.0–31.2) / 407.86 | 117.2 (116.5–118.3) / 2434.83 | 314.7 (305.6–327.5) / 6070.71 |
| Split tile | 73.1 (72.8–74.6) / 1497.21 | 31.0 (30.9–31.2) / 407.87 | 113.0 (112.2–130.1) / 2265.81 | 302.4 (296.2–316.0) / 5669.91 |

**Shares of the measured gap.** One decode of each stream with an
instruction regression (BA1, HCAFR4 and 720p) adds 79.34 million
instructions in total. The 1080p count *fell* by 298.09 million, so
there is no positive gap to allocate there. The percentages below
divide independent instruction savings by 79.34 million. The estimates
overlap and cannot be added to explain wall time.
The original host's percentages cannot be apportioned from these data.

| Bucket | Fraction of the positive instruction gap |
|---|---|
| 1. Dispatch | 0% recovered. Switching to leaves **adds** 284.80M on current snek. |
| 2. Existing work | References save 10.55M (13.3%), rounded average 4.69M (5.9%). |
| 3. New translator defect | 0% of the historical gap. Splitting the leaf saves 289.03M, 101.5% of the separate leaf penalty across those three streams. |
| 4. Codec | Fixed scan saves 49.88M (62.9%). Forcing the source inline hint separately saves 3.40M (4.3%). |

For instance, the fixed scan saves more instructions on HCAFR4 than
the entire net change there. Other changes offset costs, and the
experiments interact through inlining and code layout. Assigning the
remainder to bounds checks would overstate the evidence.

### 1. AVX2 dispatch

The dispatch builds used snek `b12046f01fd0183f62cf86f0c525f536e0e6aa34`
and Rattle `02de178b9799f273b1f11f84d6f565fd8d326263` on the same
`78a3a50e` sources. The pinned release lacks leaf mode. I regenerated
schema 3 MIR (`96aba116ac13`) in a temporary two-crate workspace with
`rbsp`, marked a first case for scripts missing a Miri selection, documented
the indirect byte-script coverage, and removed duplicate Debug and
RefUnwindSafe implementations from the generated APIs. I compared
`avx2 = true` with [leaf dispatch](simd.md#avx2-and-fma-in-a-build-for-any-x86-64)
using five roots under `kodecs_h264::` — `deblock::deblock`, `luma`,
`chroma_pair`, `decode_residual::impl-Factors4::add` and
`decode_residual::impl-Factors8::add`.

Leaf dispatch reduced linked benchmark `.text` from 1,074,835 to
920,739 bytes (−14.3%). It added 7.4%, 3.0%, 7.1% and 8.9% instructions.
Wall medians moved +2.3%, +0.04% (inconclusive), +4.1% and +8.3%.

### 2. Existing compiler work

- [#728](https://github.com/kixel-ai/snek/issues/728). To estimate the
  effect of alias and range facts, I used shared references for Factors4
  and its 16 levels, in-allocation pointer adds for the bounded index
  operations in `scale`, and an exclusive slice at the deblock entry.
  This is a local proxy. Shipping such facts requires proof metadata.
  In AVX2 `scale`, the stack reservation fell from 184 to 80 bytes and
  static instructions from 288 to 270. Deblock stayed at 2,825 instructions.
- [#596](https://github.com/kixel-ai/snek/issues/596). In the weak luma
  filter I expressed `(p0 + q0 + 1) >> 1` as the existing `avg_u8` on
  the original bytes followed by widening. This is exact for all byte
  pairs. Both AVX2 deblock bodies already have four `vpavgb` sites.
  This tests one rounded-average opportunity. It says nothing about
  masked memory or dot products absent from that expression.

### 3. Generated code

**A dispatch entry can also be an internal helper.** In leaf mode
`filter_edge` needs a checked entry to the AVX2 copy of its always-inline
`tile`. The explicit deblock root already runs inside AVX2.
[fold.rs](https://github.com/kixel-ai/snek/blob/42dcef6a459dcd30bf13bc69b34c60e420e044da/mir2rs/src/fold.rs#L110-L121) dropped `inline(always)`
for the shared entry because rustc forbids combining it with
`target_feature`. The inner caller lost specialization too.
On BA1 the standalone tile took 21.70% of samples.

In the split experiment I kept the qualified entry for dispatch and
gave its body `inline(always)` for direct calls within AVX2. The three
tile calls in AVX2 deblock disappeared. Linked `.text` grew to 931,347
bytes. Against leaves, instructions changed −7.42%, about 0%, −6.94%
and −6.60%. BA1 time fell 4.5%. Other time ranges overlap. mir2rs now
[writes this split](simd.md#avx2-and-fma-in-a-build-for-any-x86-64), which
the synthetic loop of `simd_tiles` exercises. Decode has not been measured with it.

Could a plain `#[inline]` on the qualified tile do the same? In a
separate run comparing leaves, that hint and the split under the same
protocol, the hint kept all three calls. Linked `.text` grew to 925,539
bytes. Median counts with the hint were 1,614.95, 407.86, 2,431.64 and
6,062.48 million, within 0.15% of leaves. All four time ranges overlapped
those of leaves. The split again removed all three calls.

The speed build respects `#[inline]` on Factors4 scale and
`#[inline(always)]` on the deblock lanes. Forcing scale into its callers
by changing the hint to always-inline (inheriting AVX2 only inside
qualified callers) saved 4.4%, 3.1% and 2.6% wall time on the first
three streams. The source hint permits outlining.

The old out-of-line shift in the simulation
already has [dedicated lowering](https://github.com/kixel-ai/snek/commit/61d1f5f11)
on main. The straight-line [fusion pass](../mir2rs/src/fuse.rs) emits
pack and average helpers. AVX2 chroma pair contains 24 `vpavgb` and
six `vpackuswb` sites. The branched filter experiment above gives no
evidence of a missing average instruction.

The AVX2 slice entry reserves 12,232 stack bytes. Reconstruct has
886 stack-relative operands including local arrays, arguments and
potential spills. The decoder passes state by pointer and planes as
pointer/length pairs. The samples do not isolate a redundant boundary
conversion or an avoidable spill.

### 4. Codec layout and bounds

[Factors4 scale](https://github.com/moq-dev/kodecs/blob/78a3a50ed1ccb34c5c8db252445b4283b18e1a28/kodecs-h264/src/decode_residual.rt#L89)
scatters 15 or 16 levels through the zigzag table. I substituted two
fixed permutations selected by the presence of separately coded DC,
leaving the range tests and wide fallback intact. In AVX2 scale this
removed eight `vpextrb` sites and reduced the frame from 184 to 152 bytes.
It reduced instructions by 1.21%, 1.69%, 1.10% and 0.20%. BA1 and 720p
time fell 1.9% and 1.3%. Try the two fixed permutations and the scale
inline hint separately in [kodecs #937](https://github.com/moq-dev/kodecs/issues/937).

[`Area::placed`](https://github.com/moq-dev/kodecs/blob/78a3a50ed1ccb34c5c8db252445b4283b18e1a28/kodecs-h264/src/decode_inter.rt)
bounds dimensions from above. It supplies neither the exact widths nor
the footprint in each plane. The chroma pair stride, footprint and width
checks (AVX2 `f101_chroma_pair`, offsets `[0x1e,0xd8)`, including intervening
loads) sampled at 0.24%, 0.03%, 0.18% and 0.24% of all cycles. Sampling
skid and inlined luma checks prevent treating that as the cost of all
bounds checks. Keep them until the caller proves the stronger facts.

## Validation

Rattle proves 64-bit MIR. The existing proof obligations and
`mir2llvm-tv` SMT validation of covered pre-`opt` LLVM IR are unchanged.
The generated Rust, profiles, temporary experiments and replay comparisons
are **tested only**. The eight generated-module builds in
the table and the separate inline-hint build each matched all 429
decoded pictures and 352 recorded byte-script answers in a separate replay.
The scripts exercise the typed API indirectly. This does not establish
direct interpreter coverage of each export. No H.264 sources or modified
translators ship here.
