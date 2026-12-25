# kongest

<!-- proven: facade -->
| Claim | How we know |
|---|---|
| [`kongest`](#kongest), moq's congestion control, never panics, overflows or reads out of bounds | **Proven** by Rattle, about its MIR, [in detail](#kongest) |
| `facade`, by which Rust calls it, does what its contracts say, and each call ends | **Proven** by Rattle, about its MIR |
| `kongest` decides the same as moq's own, in Rattle and in Rust | **Tested**, [inside moq](#inside-moq) too |
<!-- /proven -->

| Claim | How we know |
|---|---|
| No function in [`kongest`](src) panics, overflows, divides by zero or indexes out of bounds, and no float operator gives a NaN | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| Every function in it ends, except `clone_box`, which copies a controller behind a `dyn` | **Proven** |
| BBR3's window is never below 4 datagrams, nor CUBIC's below 2. BBR3's send quantum is 1,200 bytes to 64 KiB | **Proven** |
| A bucket never holds more than its burst, and holds no credit while it is in debt. At a given rate, a packet only leaves once all before it are paid for. The time to earn some bytes is rounded up, by less than a nanosecond | **Proven** |
| The port does what moq's `kongest` does | **Tested.** Both give the same answers to 2.2 million calls, from a [simulated bottleneck](../../parity/kongest/src/simulate.rs) that runs each controller on 14 paths. Of six planted mistakes in the port, five fail that test. A 1% change to how fast the delay detector's threshold falls passes it |
| [`kio::clock::Instant`](../kio) and [`rand_pcg`](../rand_pcg) stand in for the real crates | **Tested** against them on [557 calls](../../parity/stand_ins.txt). Three planted mistakes all fail that test |
| BBR3 and CUBIC are good congestion controllers | Neither |

A few things differ from moq's code. The struct that holds each bandwidth, gain or time also states how large it can be, which is what rules out a NaN. Many counters saturate where moq's would panic in a debug build. CUBIC takes an MTU of 0 as 1. Its cube root is the nearest float, where Rust's depends on the platform. `lab`'s controllers aren't ported. Unlike moq's code, the port keeps what several packets or ACKs would work out again: the pacing rate in whole bytes, the burst, the bytes a delayed ACK may hold back, and CUBIC's curves.

[`just kongest`](../kongest.sh) proves it and makes both comparisons. `just ci` makes only the second, from what the first recorded. `just drift` lists the files that [we ported](snek.toml) and have changed on moq's `main` since.

## Inside moq

`mir2rs` can't export a trait object or a `Duration`, so a second proven crate, [`facade`](facade/src/main.rt), has a plain type for each controller, which takes times as integers. [`generated/kongest`](../../generated/kongest) is its Rust. [One file](../../generated/kongest/moq/translated.rs), which is only tested, puts that behind moq's own types and traits, so no code that uses `kongest` changes.

We ran that in a copy of moq at [`7274b5e`](https://github.com/moq-dev/moq/tree/7274b5ec45122df3e38b0712f8ce0416d17b1f78), in two ways:

- **`replace`**: moq gets the translation wherever it makes BBR3, CUBIC, their `Delivery` or a `Pacer`. 23 of its tests fail if one `<` is translated as `<=`.
- **`lockstep`**: moq's own code runs, and asks the translation the same. The first answer or counter that isn't the same, to the last bit, panics. That same mistake fails 637 tests.

| **Tested**, each both ways | `replace` | `lockstep` |
|---|---|---|
| `kongest`, `kuic`, `moq-tokio` and `moq-uring`, in debug, with `lab` | All 2,340 pass | All 2,467 pass |
| `kongest` and `kuic`, in release | All 1,539 pass | All 1,666 pass |
| The same, with AddressSanitizer, but for 7 of `kuic`'s that leak in the original too | All 1,533 pass | All 1,660 pass |
| `just rs quic-sim`, 4,096 random connections and the long comparisons | Pass | Pass |
| `bench/cc-sim`, which compares stacks behind a bottleneck | The same scorecard | The same scorecard |
| `kongest` and `kuic` on ARM64 Linux, in release | Not run | All 1,666 pass |

- The port has followed moq to [`e54eebe`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987), where only `lockstep` in debug ran again: all 2,594 pass.
- 127 tests read or write private fields of moq's, so `replace` leaves them out. Once such a test changes moq's state itself, `lockstep` stops comparing, as it does in 60 of `kongest`'s.
- The [`_ablation`](https://github.com/moq-dev/moq/blob/7274b5ec45122df3e38b0712f8ce0416d17b1f78/rs/kongest/Cargo.toml) switches aren't ported. With one, `replace` runs moq's own BBR3. `cc-sim` sets one on each BBR3, so there only `lockstep` says anything about it.

**It takes fewer instructions**, by `swole sim` on x86-64:

| Against moq's own | Instructions |
|---|---|
| `kuic`'s 166 benchmarks, whose controller does nothing, so only `Delivery` differs | -0.2% to +0.1%, median 0 |
| 8 of those with BBR3 as moq configures it | -2.1% to 0%, median -1.0% |
| [Only a controller](../../generated/kongest/moq/congestion.rs), sending 10,000 packets over a bottleneck | BBR3: -30% to -16%. CUBIC: -17% to -5% |

Most of that is not from Rattle: before the port kept those values, it took 3% fewer to 2% more. moq's own Rust could keep them too.

- With one packet an ACK, BBR3 but for its pacer goes from 13.1 to 8.6 million. The rate sample stays a local, and the bandwidth's product with the ACK delay is only worked out when one of the two changes.
- Its pacer's `delay` goes from 5.3 to 3.6 million. It divides 64 bits, not 128, whenever they are enough, and a new burst is only worked out for a new rate.
- BBR3's gain is smallest with 64 packets an ACK, where less of the work is on ACKs.
- CUBIC gains least with one packet an ACK, as it then still works out its curves for each packet.
- Each loss event allocates once, for the list of its packets, where the original never does. The benchmark's executable has 10% more code.

**So moq keeps its own `kongest`**, to get the same optimizations by hand, and `lockstep` checks it against the translation. To ship the translation instead, moq's next breaking release would have to say:

- `kongest`, and all that uses it, no longer compiles for 32-bit targets but wasm32 and armv7. moq ships its CLI and its Android library for armv7, where we test `kongest` alone and not inside moq.
- `kio::clock::Instant` gets `to_nanos` and `from_nanos`, which only `kio` has now.
- What moq's debug builds panic at, such as a counter that overflows, saturates.
- What isn't proven, such as running out of memory, aborts rather than panics.
- `Debug` of `Delivery` and `Pacer` leaves out their private fields.
- CUBIC takes an MTU of 0 as 1.
