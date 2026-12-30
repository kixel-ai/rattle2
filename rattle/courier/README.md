# A Rattle queue backed by a Rust thread

<!-- proven: courier_raw courier_c courier_py courier_node courier_kt courier_node_raw courier_pyraw -->
| Claim | How we know |
|---|---|
| [`courier`](src/queue.rt) returns the input bytes on success, preserves the old reply on failure and empties the queue on take | **Proven** by Rattle for the 64-bit MIR, assuming the three [driver contracts](imports.axioms) of [`courier_raw`](../courier_raw/src/lib.rt) |
| The entry points of [`courier_c`](../courier_c), [`courier_py`](../courier_py), [`courier_node`](../courier_node) and [`courier_kt`](../courier_kt) with [`courier_pyraw`](../courier_pyraw) and [`courier_node_raw`](../courier_node_raw) keep the queue's preconditions and stay in bounds | **Proven** by Rattle for their 64-bit MIR, assuming the [driver](imports.axioms) and each program's foreign contracts for [C](../courier_c/imports.axioms), [Python](../courier_py/imports.axioms), [Node](../courier_node/imports.axioms) and [JNI](../courier_kt/imports.axioms) |
| The LLVM of the C, Python and Node entry points in [`courier_c`](../courier_c), [`courier_py`](../courier_py) and [`courier_node`](../courier_node) does before `opt` what their MIR says | **Validated** by [`mir2llvm-tv`](../../docs/mir2llvm.md#each-function-against-its-mir) on each native target, up to the calls of the driver and the host |
| The [Rust driver](driver.rs), optimized translation, linking and packaged bindings preserve the recorded bytes and lifetime rules | **Tested** by [C, Python, Go and Node consumers](../../snek-ffi/drivers/test.sh) against [Rattle's answers](mir/calls.txt) on Linux x64. The JNI library is only linked there and its exports checked, as nothing calls it |
<!-- /proven -->

The [manifest](snek.toml) lists the Rattle methods in `[ffi].exports` and the repository-relative Cargo manifests in `[c].drivers`. Keep `[c].exports` empty on this facade. The generated programs own the C, Python, Node and JNI entry points. Each driver needs a locked Cargo library with `crate-type = ["staticlib"]`.

Declare each foreign operation once in an `unsafe extern "Rattle"` block. This lets the interpreter run [model bodies](src/driver.rt) with `#[unsafe(defines(...))]`. Put those bodies in the facade's `src/driver.rt` so the generator can include them in each proof program. Map the paths to Rust `extern "C"` symbols in `[c.imports]`. The translator substitutes those calls at the C ABI. Review every contract and its reason in `imports.axioms` before committing. The generated programs include the same assumptions alongside their own host contracts.

The opaque `Worker` crosses as a pointer. Only Rust allocates, inspects and frees the real worker. The queue owns the optional box, lends it exclusively for a send and hands it back once on drop. A failed spawn leaves the queue unavailable. A driver must support every thread and borrow its model permits. Here the real worker can move between threads but contains a receiver that cannot be shared directly. Only exclusive calls reach it. Shared queue methods read the reply alone. Each borrowed slice crosses as a pointer and length. Rust copies the request before sending it to the thread, waits for the owned message, then copies into the equally sized reply while both borrows are live. No borrowed address escapes. `view` lends the reply and `take` moves out its vector.

```sh
snek prove --check courier
snek ffi courier --lang c,cpp,go,python,swift,kotlin,node --check
snek ffi pack courier --lang c,go,python,node --target linux-x64
```

Run `snek-ffi/drivers/test.sh` on each host to pack and call the static library. Pass a comma-separated target list to pack and check exports with installed cross SDKs, for example `mac-arm64,mac-x64,ios-arm64,ios-simulator-arm64`, `android-arm64,android-x64`, `windows-arm64,windows-x64` or `linux-arm64,linux-x64`. A missing Rust target or SDK fails the requested build.

The [driver test](../../snek-ffi/drivers/consume.sh) runs Go with `-asan` and `-race`. C and Python load packages built with an instrumented Rust driver and standard library under AddressSanitizer and ThreadSanitizer. CPython's shutdown allocations are excluded from leak checking. The test also exercises a free during a live borrow. Python rejects it and C defers destruction until release. Go has no such borrow, so there a view of the freed queue has to be refused. The test deliberately omits an axiom and leaks a driver export to check that each build fails.
