# SHA-256

<!-- proven -->
| Claim | How we know |
|---|---|
| [`sha256`](src/lib.rt) and its `initial`, `compress` and `sha256::bytes` functions return the values in [their specification](specs/Lib.antt) | **Proven** by Rattle, about their 64-bit MIR |
| No shipped function of `sha256` allocates, frees, waits, wakes, makes a system call or panics, as [`specs/Allows.antt`](specs/Allows.antt) says | **Proven** by Rattle, about their 64-bit MIR. It says nothing of stack use |
| `sha256` gives the published digests of three FIPS 180-4 messages, and those of Python's `hashlib` for lengths around each end of a block and of its padding | **Tested**, by [`src/test.rt`](src/test.rt) in `just ci` |
<!-- /proven -->

`sha256` borrows the message as a `&[u8]` and hashes its whole blocks where they are. What is left, with the padding, goes into one or two 64-byte blocks on the stack. To process whole blocks, start with `initial()`, pass the state and a borrowed 64-byte block to `compress` for each block, then call `bytes` to serialize the state. Callers using these three functions supply the padding and the original message length themselves.

[The native runner](../snek_runner/README.md) uses those functions to check the compiler in parallel. The [runner tests](../test_runner.sh) exercise the file reads and checks across block ranges. The proof above covers the functions' contracts. It does not establish that the runner read the intended file or split it correctly.

## Compiler hashing

The fork exposes exact `sha256_rounds` and `sha256_schedule` operations. This crate keeps its scalar loops until a shipped backend enables those operations as hardware instructions. `mir2llvm` can lower them to SHA-NI on x86-64 or SHA2 on ARM64 when the target features are enabled, but the pinned Rattle x86-64-v3 backend and default hosted ARM64 backend do not do so.

On 2026-12-28, the old scalar runner and the runner from this change hashed the same pinned compiler with the same seven saved block-boundary states. Each row has five alternating A/B trials, one warmup per trial, and one measured process invocation from `hyperfine`, gated with `quest gate`. The command checked the runner's `confirm` response and exit status for every trial.

| Host and CPU feature | Scalar median (range) | SIMD median (range) | Change |
|---|---:|---:|---:|
| x86-64 Linux, Intel Core Ultra 7 270K Plus, `sha_ni` present, generic Rattle backend | 69.1 ms (67.0–73.0) | 121.0 ms (119.4–131.8) | 1.75× slower |
| ARM64 Linux, Neoverse-V3, `sha2` present, generic hosted backend | 83.0 ms (81.8–84.6) | 98.6 ms (98.3–102.9) | 1.19× slower |

These measurements include process startup, the seven-way compiler read, SHA-256, and the runner's sealed response. They are a latency check for the end-to-end runner confirmation path, not a proof or a constant-time result. They are why the scalar implementation remains shipped. The hardware lowering and its parity with the MIR interpreter remain tested by the `mir2llvm` and CI suites, and acceleration remains follow-up work once a shipped backend can select it.
