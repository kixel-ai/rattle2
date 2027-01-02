# Kernels on vectors

<!-- proven: h264_transform simd_tiles wire_simd -->
| Claim | How we know |
|---|---|
| [`h264_transform`](#kernels-on-vectors), H.264's 4x4 SATD, transform and quantization with `Simd`, gives what the matrices say, and so does the same without vectors | **Proven** by Rattle, about its MIR, [in detail](#kernels-on-vectors) |
| [`wire_simd`](#kernels-on-vectors), runs of QUIC varints and repeating masks with `Simd`, reads and writes what its scalar versions do | **Proven** by Rattle, about its MIR, [in detail](#kernels-on-vectors) |
| [`simd_tiles`](#avx2-and-fma-in-a-build-for-any-x86-64), which only exists to test and measure leaf dispatch, turns each whole tile of 8 by 8 bytes as its contract says and leaves the rest | **Proven** by Rattle, about its MIR. Its Rust is only tested |
| Those vectors become the right SSE2, AVX2, NEON and `simd128` instructions | **Tested**, [in detail](#kernels-on-vectors) |
<!-- /proven -->

[`rattle/h264_transform`](../rattle/h264_transform/src/main.rt) has the SATD, the forward transform and the quantization of a 4x4 block from [`kodecs-h264`](https://github.com/moq-dev/kodecs/blob/df83e17e3e0e6193c0e7d907cd8e5b763989aae9/kodecs-h264/src/encode/transform.rs). [`rattle/wire_simd`](../rattle/wire_simd/src/main.rt) reads runs of QUIC varints, and does the XOR with four repeating bytes that masks a WebSocket payload or a QUIC packet number. Only the payload is long enough for vectors. Each of those is there twice, with `Simd<T, N>` and one element at a time. Those of H.264 also take four blocks side by side on `Simd<i16, 16>` (`satd16x4`, `forward16x4`, `quant16x4`), and `satd16x16` sums the cost of a macroblock, as `kodecs-h264` now does by hand. `wire_simd`'s `blend`, from a video decoder, is there once, and only to test how a clamp and a mean are translated.

| Claim | How we know |
|---|---|
| No kernel panics, overflows or reads out of bounds, and each ends (`#![never_panics]`, `#![total]`) | **Proven** |
| **SATD, transform and quantization give what [the matrices](../rattle/h264_transform/specs/Lib.antt) say,** with vectors and without, and four at once, so all are equal. `satd16x16` is the sum over its 16 blocks | **Proven** |
| **A run of varints** has as many values as fit, each as `kuic_varint` [specifies it](../rattle/kuic_base/README.md#quic-base), and stops only at the end of either slice, with vectors and without | **Proven** ([`ReadsAll`](../rattle/wire_simd/specs/Lib.antt)). The values after the run can be anything |
| **A mask** changes each byte by the right one of the key, with vectors and without | **Proven** (`masked`) |
| `blend` gives the mean of each byte with a sample clamped to a byte, rounded up | **Proven** (`blended`) |
| A clamp to bytes and a mean of bytes become an instruction each, such as `packuswb` and `pavgb`, or `sqxtun` and `urhadd` | **Tested** by [reading the assembly](../mir2rs/tests/sets.rs) of `blend`, on x86-64 and ARM64 |
| The Rust does what Rattle's interpreter does, on each set of registers | **Tested** on 192 and 258 inputs with SSE2, [AVX2 and FMA](#avx2-and-fma-in-a-build-for-any-x86-64), NEON natively on ARM64 Linux and ARM64 macOS, `simd128` when the rustc probe passes, and loops, with debug checks. SSE2 also runs in release, AddressSanitizer and Miri, and the loops in Miri and on armv7 |
| It does what the original does | **Tested** against `kodecs-h264`'s source on 200,000 random blocks and 20,000 macroblocks, and against other varint and mask code on 50,000 runs and 2,000 lengths, [with fewer in debug and on 32 bits](testing.md#which-tests-run-on-32-bits). The RFCs' examples pass too |

**Rattle's proof says nothing about the instructions.** They are ours, and only tested.

**For wasm32, omit `+simd128` on affected compilers.** LLVM 23 can turn scalar loops into [incorrect vectorized right shifts](https://github.com/kixel-ai/snek/issues/887). This includes loops built with `--cfg mir2rs_scalar`. While the [rustc probe](../mir2rs-rt/src/wasm.rs) fails, the [SIMD test target](testing.md#which-tests-run-on-32-bits) checks the refusal. The wasm SIMD measurements below predate that guard.

A script that `just rs-bench` has replaced compared them with loops over the lanes (`--cfg mir2rs_scalar`), many of which LLVM still turns into vectors. Each is the median of five runs in turn, with their range. Both hosts also did other work, but the counts of instructions never changed. The rows of varints and of SATD of all 16 are from a later day, of the code as it is now. All are of a macroblock, which is 16 blocks, or of a run of 1,000 varints. "By hand" is the scalar source of `kodecs-h264` that we ported, or, for all 16 and for both steps, what [replaced it](https://github.com/moq-dev/kodecs/pull/456), which picks AVX2 as it runs. For varints it is the usual `match` on the length, and for the mask [tungstenite](https://github.com/snapview/tungstenite-rs)'s.

| x86-64, Ryzen 9 9950X, ns | Loops | SSE2 | Loops, AVX2 | AVX2 | By hand |
|---|---:|---:|---:|---:|---:|
| SATD, a block at a time | 152 (151–155) | 62 (62–63) | 93 (93–150) | 56 (56–57) | 180 (177–182) |
| SATD, 4 blocks | 161 (160–164) | 43 (42–60) | 33 (32–54) | 18.4 (18.3–18.4) | |
| SATD, all 16 | 89 (87–139) | 28 (25–35) | 42 (41–47) | 10.4 (10–10.5) | 12.5 (12.2–14) |
| Transform, a block at a time | 210 (208–212) | 70 (70–71) | 99 (97–100) | 70 (69–71) | 160 (160–161) |
| Transform, 4 blocks | 96 (96–98) | 32 (31–34) | 55 (54–56) | 18.8 (18.6–19) | |
| Quantization, a block at a time | 187 (183–190) | 111 (110–114) | 122 (121–126) | 85 (85–97) | 195 (189–198) |
| Quantization, 4 blocks | 187 (186–190) | 104 (104–106) | 63 (63–102) | 49 (49–50) | |
| Both steps, a block at a time | 529 (521–594) | 267 (264–271) | 278 (269–435) | 190 (189–191) | |
| Both steps, 4 blocks | 299 (295–305) | 156 (154–156) | 131 (131–136) | 90 (89–136) | 185 (182–193) |
| Varints, all of one byte | 477 (462–486) | 120 (114–203) | 324 (321–327) | 92 (91–93) | 423 (420–433) |
| Varints, 95% of one byte | 485 (482–691) | 196 (190–205) | 542 (336–575) | 179 (176–184) | 554 (540–703) |
| Varints, half of one byte | 591 (585–883) | 386 (381–486) | 530 (525–570) | 382 (379–385) | 634 (610–715) |
| Mask of 1,200 bytes | 16.7 (16.7–16.8) | 15 (14.5–25.4) | 13.2 (13–13.3) | 12.8 (12.7–13.1) | 15.5 (13–24) |

| | ARM64, Neoverse-V3, ns: loops | NEON | By hand | wasm32, in wasmtime, cycles: loops | `simd128` | By hand |
|---|---:|---:|---:|---:|---:|---:|
| SATD, a block at a time | 187 (187–192) | 80 | 187 (186–187) | 1,577 (1,577–1,591) | 1,364 (1,343–1,370) | 1,399 (1,384–1,402) |
| SATD, 4 blocks | 190 (190–191) | 56 | | 1,018 (999–1,030) | 420 (408–424) | |
| SATD, all 16 | 159 (158–159) | 49.5 (49–50.5) | 46.8 (46.5–47.5) | 2,377 (2,186–2,434) | 196 (194–197) | 227 (225–232) |
| Transform, a block at a time | 190 | 99 | 217 (216–217) | 1,417 (1,408–1,452) | 1,459 (1,450–1,465) | 1,426 (1,415–1,446) |
| Transform, 4 blocks | 190 | 67 (66–67) | | 1,007 (967–1,080) | 495 (484–508) | |
| Quantization, a block at a time | 264 | 175 (123–209) | 245 (245–249) | 1,553 (1,544–1,558) | 573 (565–593) | 1,574 (1,534–1,601) |
| Quantization, 4 blocks | 309 | 130 (130–131) | | 1,520 (1,504–1,568) | 448 (437–454) | |
| Both steps, a block at a time | 553 (552–554) | 245 (245–251) | | 3,077 (3,065–3,177) | 2,654 (2,629–2,656) | |
| Both steps, 4 blocks | 503 (503–504) | 206 | 362 (362–367) | 2,847 (2,828–3,243) | 1,242 (1,075–1,261) | 2,632 (2,592–2,815) |
| Varints, all of one byte | 217 (215–218) | 170 (170–171) | 478 (478–603) | 2,334 (2,269–2,703) | 1,136 (1,131–1,233) | 3,856 (3,178–6,746) |
| Varints, 95% of one byte | 365 (364–373) | 263 (261–271) | 481 (481–482) | 3,180 (2,909–4,500) | 2,901 (1,917–3,806) | 7,691 (5,337–8,256) |
| Varints, half of one byte | 817 (806–821) | 788 (778–828) | 901 (884–902) | 5,887 (4,754–8,301) | 4,044 (4,018–4,059) | 6,223 (5,774–6,657) |
| Mask of 1,200 bytes | 28.5 (28.2–28.6) | 26.5 (26.5–26.6) | 19.4 | 2,188 (1,991–2,206) | 143 (135–148) | 88 (75–91) |

| Instructions | SSE2 | By hand | AVX2 | By hand | NEON | By hand | `simd128` | By hand |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| SATD, a block at a time | 1,796 | 6,356 | 1,588 | 5,556 | 1,165 | 4,285 | 4,105 | 8,554 |
| SATD, 4 blocks | 906 | | 486 | | 596 | | 1,480 | |
| SATD, all 16 | 745 | 536 | 242 | 534 | 405 | 552 | 1,013 | 1,324 |
| Transform, a block at a time | 2,111 | 5,020 | 1,982 | 4,972 | 1,518 | 3,911 | 4,187 | 7,771 |
| Transform, 4 blocks | 978 | | 502 | | 643 | | 1,640 | |
| Quantization, a block at a time | 2,640 | 4,902 | 1,760 | 4,786 | 1,498 | 5,066 | 2,914 | 8,840 |
| Quantization, 4 blocks | 2,213 | | 1,205 | | 1,090 | | 2,407 | |
| Both steps, a block at a time | 4,625 | | 3,634 | | 2,926 | | 6,825 | |
| Both steps, 4 blocks | 3,270 | 3,782 | 1,669 | 3,556 | 1,682 | 3,231 | 4,254 | 12,175 |
| Varints, all of one byte | 4,433 | 15,021 | 3,048 | 15,021 | 3,042 | 13,018 | 9,382 | 24,025 |
| Varints, 95% of one byte | 7,551 | 15,347 | 6,522 | 15,347 | 6,342 | 13,355 | 14,698 | 24,820 |
| Varints, half of one byte | 14,334 | 18,340 | 14,017 | 18,340 | 12,846 | 16,511 | 29,679 | 32,960 |
| Mask of 1,200 bytes | 421 | 400 | 255 | 180 | 473 | 316 | 1,223 | 689 |

`just rs-bench h264_transform wire_simd` counts the instructions of ours and of those by hand, and `--wall` takes the time.

- **Four blocks at once keep up with `kodecs-h264`,** but for some SATDs. Both steps together take from about half to 84% of its time. SATD takes 83% of its time in a build for AVX2, 86% of its cycles on wasm32, and 1.06 times as long on ARM64. A build for any x86-64 [picks AVX2 as it runs](#avx2-and-fma-in-a-build-for-any-x86-64), and is as fast but for that.
- **Checked numbers are what wasm32 pays for.** Rattle proved `core` for 64 bits, so on 32 `mir2rs` checks arithmetic, and will until there is a proof. LLVM leaves more small functions with checks in them as calls, and their vectors then go through memory. `satd16x16` is `#[inline]`, so where the caller's strides are constants, as in this benchmark, LLVM folds most checks, and it takes 1,013 instructions, not 1,745. With strides that LLVM can't see, it takes 1,512, still 14% more than by hand (1,325), and by a noisier measure about 13% more cycles.
- **The transform of one block is no faster than a loop on `simd128`.** It runs half the instructions, but wasmtime stores some arguments of each call as 4 bytes and loads them as 8, for which the CPU waits, in the loops too. With four blocks at once there are a quarter of the calls, and it takes half the time of the loops.
- **Varints of mixed lengths** beat the code by hand on each target. Any eight fit in 64 bytes, so where that many are left, one check of the bytes is enough for all eight. Each is then a tree of two branches on its first byte and a load of 1, 2, 4 or 8 bytes, whose tag is masked off, not subtracted, as a subtraction is checked on 32 bits. Before, it was a chain of three branches, which LLVM unrolled, and half of one byte took 1,161 ns on ARM64.
- **At 95% of one byte, x86-64 paid for that.** The new loop runs 6 to 10% fewer instructions than the one before, but took 7 to 15% more cycles in this benchmark on a quiet core. ARM64 took 22% fewer.

**Why some lost to the loops**, as they did before:

- **AVX2 waited for its own stores.** LLVM stored 32 bytes as the two halves they came from, and the caller then loaded all of them, which a CPU can't forward: 25 times for a macroblock's transform. `mir2rs` now keeps what a shuffle gives in one register, with an `asm!` of no instructions. LLVM doesn't unroll a loop with an `asm!`, so nothing else has one but a cast that widens on AVX2.
- **wasm has no shift by a different amount for each lane,** and LLVM makes such shifts from a multiplication by powers of two, one lane at a time. It also stored some vectors lane by lane. An instruction that changes nothing hides both from it.
- **NEON had too many instructions, not slow ones.** The Neoverse-V3 ran two vector instructions in a cycle, and eight varints took 19, to look at their lengths and widen them to 64 bits. A table lookup for each register does it now, and a multiplication gathers the eight top bits. LLVM also added moves that change nothing to shuffles of pairs and fours of lanes, so `mir2rs` picks the instruction itself where each register takes turns from two others.

## AVX2 and FMA in a build for any x86-64

With `avx2 = true` in the `[rs]` of [a crate's `snek.toml`](proving.md#a-crates-snektoml), `mir2rs` writes each export that reaches a vector or a `mul_add` twice, with all that it calls: once for the build's own registers, and once with `#[target_feature(enable = "avx2,fma")]`. The export picks one at each call, and callers change nothing. A build that has AVX2 and FMA already, any other architecture and `--cfg mir2rs_scalar` have no second copy and no choice. An export that takes a callback keeps the build's own registers.

For parsers, use `avx2 = "leaves"`. The call to the first function with a SIMD local, a vector operation or a `mul_add` picks a set. Only that function and what it calls get a second copy. Calls inside the AVX2 copy stay in it. In [`kodecs_h264`](../rattle/kodecs_h264/snek.toml) and [`moq_mux_core`](../rattle/moq_mux_core/snek.toml), this puts the check at `rbsp::start_code::find` and keeps one copy of the parser. Indirect calls and stand-ins alone never select a leaf.

To move the check outside a loop, add `avx2-roots = ["crate_name::path::to_loop"]` beside `avx2 = "leaves"`. Each path must name a function reached from an eligible export that itself reaches SIMD or a `mul_add`. Other paths still pick at their first SIMD use. In a library of several crates, each module keeps its crate's mode.

**A root still inlines an `#[inline(always)]` helper that other paths pick directly.** rustc refuses `inline(always)` on a function with features of its own, so in a speed build `mir2rs` writes such a helper as two functions: a body, which its AVX2 callers inline, and an entry with the features, which the choice calls and which only forwards to the body. With one function the root called the helper on every iteration, [as H.264's deblocking did](mir2rs-h264-decode.md#3-generated-code). A helper stays one function if it is recursive, its address is taken or no AVX2 code calls it directly.

[`simd_tiles`](../rattle/simd_tiles/src/main.rt) measures this. It turns tiles of 8 by 8 bytes, in a loop that is a root and always turns clockwise, and by an export that takes the direction:

| AVX2 picked as it runs, on a Core Ultra 7 270K Plus | One function | Body and entry | By hand |
|---|---:|---:|---:|
| Loop over 1 tile, instructions | 130 | 122 | 620 |
| Loop over 3 tiles | 278 | 240 | 1,808 |
| Loop over 64 tiles | 4,792 | 3,423 | 38,042 |
| One tile, clockwise | 154 | 153 | 623 |
| One tile, the other way | 172 | 171 | 558 |
| Loop over 1 tile, ns | 8.9 | 6.0 | 16.9 |
| Loop over 3 tiles | 11.3 | 8.7 | 48 |
| Loop over 64 tiles | 212 | 156 | 1,016 |

The loop over 64 tiles took 26% less time. The other export took between 11 and 17 ns with both translators, too noisy to tell a difference. The split cost 1,888 bytes in the x86-64 speed build. The size goal never splits, and only x86-64 has a choice of registers.

Here and below, before → after compares the same MIR translated without and with the split. A single figure holds for both. The linked size is the `.text` of a program that calls both exports, or the whole module on wasm32.

| Build | Loop over 1, 3 and 64 tiles | One tile, clockwise and the other way | Linked bytes, before → after |
|---|---:|---:|---:|
| x86-64, AVX2 | above | above | 247,267 → 249,155 |
| x86-64, AVX2, size goal, instructions | 307, 783, 15,301 | 348, 339 | 243,203 → 243,203 |
| x86-64, SSE2 as it runs, instructions | 334, 657, 10,109 | 386, 384 | the same program |
| x86-64, SSE2 as it runs, size goal, instructions | 658, 1,870, 38,836 | 695, 686 | the same program |
| ARM64, NEON, Neoverse-V3, ns | 20.8, 55.6, 1,111 | 10.3, 9.6–9.8 | 217,328 → 217,328 |
| ARM64, NEON, size goal, ns | 35.10 → 35.12, 99.25 → 99.30, 2,073 → 2,074 | 37.85 → 37.87, 37.39 → 37.38 | 215,248 → 215,248 |
| wasm32, `simd128`, host instructions | 430, 1,208, 24,937 | 375, 384 | 30,094 → 30,094 |
| wasm32, `simd128`, size goal, host instructions | 1,260, 3,704, 78,246 | 1,285, 1,278 | 28,925 → 28,925 |

For the NEON size goal and both wasm32 goals we alternated the two builds five times on shared hosts. We kept rustc at `-Copt-level=3` even when asking `mir2rs` for size. Swole timed [`tiles`](../generated/simd_tiles/benches/tiles.rs) on the Neoverse-V3. On a Ryzen 9 9950X, [as for the other kernels](https://github.com/kixel-ai/snek/blob/e3bb05c4e5231b0ebcc2fb7fb08e004793a52370/mir2rs/tests/simd_bench.sh), we precompiled the same benchmarks for `wasm32-wasip1` with Wasmtime 51.0.1. We used `perf stat` to count the extra user cycles and instructions when doubling the calls from 2 million to 4 million, or 100,000 to 200,000 for 64 tiles, on one CPU.

| Median per call (range), before → after | NEON, size, ns | `simd128`, speed, cycles | `simd128`, size, cycles |
|---|---:|---:|---:|
| Loop over 1 tile | 35.10 (35.08–35.14) → 35.12 (35.10–35.15) | 72 (61–82) → 65 (61–92) | 325 (261–373) → 306 (229–345) |
| Loop over 3 tiles | 99.25 (99.23–99.31) → 99.30 (99.28–99.44) | 207 (175–218) → 194 (176–195) | 864 (781–1,001) → 838 (799–908) |
| Loop over 64 tiles | 2,073 (2,071–2,075) → 2,074 (2,072–2,077) | 3,806 (3,649–4,158) → 3,739 (3,653–3,918) | 17,995 (16,086–26,879) → 18,663 (14,193–22,284) |
| One tile, clockwise | 37.85 (37.84–37.86) → 37.87 (37.83–37.87) | 72 (65–87) → 76 (65–91) | 304 (243–359) → 262 (256–374) |
| One tile, counterclockwise | 37.39 (37.33–37.40) → 37.38 (37.35–37.92) | 72 (64–96) → 71 (64–83) | 296 (238–343) → 339 (185–355) |

Every pair of ranges overlaps. The NEON medians moved by less than 0.1%. Even the 14% swings in the wasm32 medians are consistent with noise. The NEON benchmark executable and each precompiled wasm32 module were byte-identical before and after.

An x86-64 build with SSSE3 can look up bytes in a register. SSE4.1 adds 32-bit integer multiplication, signed byte and unsigned 16-bit min/max, signed and unsigned 32-bit min/max and 64-bit equality. The compiler's target features select these instructions without any more runtime copies.

| Claim | How we know |
|---|---|
| Both copies give what Rattle's interpreter gives, bit for bit | **Tested** on the recorded inputs of all crates that opt in, with both copies in one build, in debug, release and AddressSanitizer. The repository's SIMD test targets enable the internal `mir2rs_test_sets` cfg for their `allow_avx2` hook |
| A CPU without AVX2, or with AVX2 and no FMA, never reaches the second copy | **Tested** on the same inputs with `qemu-x86_64` (`qemu64`) and as Haswell without FMA (`--target no-avx2,no-fma`), which stop at any such instruction |
| The second copy has the instructions, and the first has none of them | **Tested** by [reading the assembly](../mir2rs/tests/sets.rs) of `wire_simd` and `loudness`, and checking for YMM registers in the AVX2 scanner of both parsers |

Instructions on a Ryzen 9 9950X, by `just rs-bench`:

| | SSE2, before | Picked as it runs | Built for AVX2 and FMA | By hand |
|---|---:|---:|---:|---:|
| SATD, a block at a time | 1,803 | 1,659 | 1,596 | 6,363 |
| SATD, all 16 | 885 | 360 | 336 | 552 |
| Transform, a block at a time | 2,121 | 2,089 | 1,993 | 4,756 |
| Transform, 4 blocks | 990 | 590 | 515 | 4,756 |
| Quantization, a block at a time | 2,680 | 1,849 | 1,802 | 4,962 |
| Quantization, 4 blocks | 2,273 | 1,409 | 1,232 | 4,962 |
| Both steps, 4 blocks | 3,380 | 2,008 | 1,672 | 3,792 |
| Varints, all of one byte | 4,545 | 3,312 | 3,297 | 15,039 |
| Varints, half of one byte | 17,441 | 17,623 | 17,309 | 18,358 |
| Mask of 1,200 bytes | 438 | 280 | 271 | 418 |
| Mask of 4 bytes | 69 | 81 | 72 | 62 |
| Start code after 30,000 bytes | 23,534 | 13,236 | 13,229 | 9,817 |
| Start code after 24 bytes | 124 | 133 | 126 | 316 |
| All units of a keyframe of 60,000 bytes | 47,357 | 22,966 | | |
| All units of frames of 20 to 275 bytes | 250,217 | 178,114 | | |
| Decibels of 480 samples | 65,263 | 3,491 | 3,297 | 29,456 |
| Gains of 480 levels | 43,418 | 2,501 | 2,492 | 36,536 |

- **The choice takes 7 to 12 instructions a call**, which is all that a call of a few bytes notices. It is one load of a byte that the first call sets.
- **The four-block kernels stay up to 20% behind a build for AVX2** in instructions. Each call takes a few hundred bytes, which the caller, still compiled for SSE2, copies 16 at a time. The rest is within 5%, but for the two shortest inputs.
- **It isn't the default, since it costs size.** The code grows from 278 to 593 bytes ([the search in `rbsp`](https://github.com/moq-dev/kodecs/blob/b1bdd46b74bd151ac62ec91a73fdcd7dbb747470/rattle/rbsp/src/start_code.rt), now kodecs'), 14,348 to 18,188 (`loudness`), 11,759 to 16,317 (`h264_transform`) 2,610 to 4,781 (`wire_simd`), and 53,028 to 63,860 (`moq_mux_core` with whole-export dispatch). Of 50 crates 27 reach a vector, 19 of them only as they compare slices, look for a byte that isn't ASCII, or take a cube root. There it grew `moq_wire` from 616 to 1,155 KB and took 1.9 times as long to compile, and most of moq's benchmarks got slower, by up to 3.9%.
- **Whole-export dispatch would double the H.264 parser** from 84 to 167 KB and take 1.4 times as long to compile. Both parsers above use leaf dispatch instead.
- **What only the first copy calls stays small** because the copies share no function. When they shared those without a vector, LLVM no longer inlined them, and the varints took a fifth more instructions in both.
