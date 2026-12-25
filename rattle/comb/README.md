# The comb filter

<!-- proven -->
| Claim | How we know |
|---|---|
| [`comb`](#the-comb-filter), Opus's pitch filter, only reads and writes inside its slices, never overflows and ends | **Proven** by Rattle, about its MIR. Its goals hold for a 32-bit `usize` too, but it uses `core`, which is proven only for 64 bits |
| `comb` gives the same samples as the Rust that it was ported from | **Tested**, [in detail](#the-comb-filter) |
<!-- /proven -->

[`rattle/comb`](src/main.rt) is the pitch filter of [`kodecs-opus`](https://github.com/moq-dev/kodecs/blob/6fd4959dda2f60ad68ff2d06033ee9b54bdd8178/kodecs-opus/src/safe/celt/comb.rs), whose indices depend on two pitch periods, an offset and a length. A caller checks those once, for all channels, and then the [generated Rust](../../generated/build.rs) checks only how long the slices are:

```rust
let fade = comb::fade(old, new, Some(Window::try_from(&weights[..])?));
let comb = comb::comb(fade, at, n).ok_or(TooShort)?; // both periods fit before `at`
comb::filter_in_place(&mut left, comb)?;             // fails only if a slice is too short
comb::filter_in_place(&mut right, comb)?;
```

**Proven**: every index is in bounds, nothing overflows, and both filters end. [The proof](proofs/Invariants.antt) is one bound and one measure per loop, and Rattle's tactic does the rest. It says nothing about which samples come out.

**Tested**: the samples are the same bits as Rattle's interpreter gives on [186 inputs](cases.py) and as [`kodecs`' own source](../../generated/comb/tests/original.rs) gives on 9,000, of music, noise and any floats, [a few of them in debug](../../docs/testing.md#which-tests-run-on-32-bits). Only which NaN it is may differ, as Rust leaves that open. That holds in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and in Miri for [15 of the first](../../docs/testing.md#which-cases-miri-runs) and a few of the others. Inside `kodecs-opus`, all of its tests pass, which compare it with C libopus bit for bit.

| [`swole`](../../generated/comb/kodecs.sh), against today's `kodecs-opus` | Instructions | Time |
|---|---|---|
| `kernel/comb_filter`, 20 ms into another slice | 14,887 to 8,343 (-44%) | 407 to 303 ns (-26%) |
| Decoding `celt-fb-stereo`, which filters in place | -0.5% | No change that we can measure |
| Encoding `celt-fb-stereo` | -0.7% | No change that we can measure |

With no bounds checks to stop at, LLVM filters four samples at a time, in both the cross-fade and the rest. The filter was under 2% of the decoder's instructions, and takes about 38% fewer.
