# Native `klaw` handoff models

<!-- proven: moq_handoff -->
| Claim | How we know |
|---|---|
| `native_klaw_handoff`'s 64-bit MIR is memory-safe, arithmetic-safe and free of panics, including its BFS and fair Tarjan-SCC calls over the real `moq_handoff` relay values | **Proven** by native Rattle with the external [`klaw`](https://github.com/kixel-ai/klaw/tree/95821e8ade1e56f677495fe302590a7c8f5448a1/rattle/klaw) core and the `moq_handoff` contracts |
| The native machine covers the same five bounded handoff configurations as `generated/moq_relay/tests/handoff.rs`, with the same reachable-state counts | **Tested** by the native executable and Rust `klaw` test, with [matching counts](#validation) |
| Both machines agree on the shortest safety traces for `BothClose`, `TookEarly` and `ExitsMidway`, and on the `ServesSome` lasso under weak and strong fairness | **Tested** by differential model runs |
<!-- /proven -->

The model is a direct `.rt` implementation of the Rust handoff machine. It stores `Giver`, `Arriving` and `Taker` from [`moq_handoff`](../moq_handoff/src/lib.rt) directly. There is no translated Rust wrapper.

## Validation

Rattle proves the 64-bit MIR of the production `.rt` relay crates and the native `klaw` BFS/Tarjan-SCC implementation. It does not prove the Rust translator, the Rust `klaw` executable, the finite model's coverage claims or the equality of two implementations. Those are tested by compiled native and Rust executables.

For the bounded handoff cases, native Rattle and Rust `klaw` report these identical BFS statistics.

| Starts | Kills | Distinct | Generated | Depth | Queue | Refused | Quiet |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0 | 82 | 158 | 11 | 14 | 908 | 18 |
| 1 | 1 | 220 | 436 | 12 | 39 | 2424 | 57 |
| 1 | 2 | 242 | 552 | 12 | 42 | 2594 | 52 |
| 2 | 1 | 720 | 1488 | 20 | 78 | 7872 | 143 |
| 3 | 2 | 2578 | 6082 | 23 | 250 | 27432 | 408 |

The [shared transcript](../../generated/moq_relay/tests/handoff.txt) checks the exact rule, shortest trace and cycle for each planted bug. The correct machine passes under weak and strong fairness. With `ServesSome`, both searches find the same stem `[Connect, Send, Receive, Serve, See]` and an empty cycle (stuttering) under either mode. The search covers only the listed bounds.

On an x86-64 Linux host, `swole bench` measured 4.640 ms per run of the native executable built with `just prove --o3 native_klaw_handoff` and 4.999 ms per run of the release Rust test binary with `--exact native_verdicts`. Both runs include process startup and the full transcript workload, with stdout discarded and compilation excluded.
