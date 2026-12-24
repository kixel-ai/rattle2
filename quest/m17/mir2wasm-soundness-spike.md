# [L] Spike a proof that mir2wasm keeps a program's meaning

## Goal

For a subset of MIR that has `spike` and `varint`, Rattle proves that the module which [`mir2wasm`](/README.md#straight-to-webassembly) writes computes what the MIR says. The six planted bugs that Rattle proves today are then refused. After that, `mir2wasm` compiles `kuic_base`, without `rustc` or LLVM.

It ships nothing.

## Plan

- **The theorem comes first**, as the first spike concluded, and coverage only after it.
- **Semantics:** in [`rattle/wasm/specs`](/rattle/wasm/specs), say what the instructions that we write do to the stack, variables and memory, and when they trap. Test that definition against wasmtime and V8 on random modules, since a proof is worth no more than it.
- **Meaning of the MIR:** use Rattle's own semantics where a proof can get at it, and otherwise a definition of ours, tested against Rattle's interpreter. Say which, as ours is then trusted.
- **Preservation:** start with arithmetic, casts and variables, then memory and layouts, and then branches and loops. The six bugs of `UNSEEN` in [`bugs.py`](/rattle/mir2wasm/bugs.py) need all of these, as one runs a loop only once and two are in layouts. If loops turn out too costly, report which bugs are refused and which aren't, and claim nothing for programs with a loop.
- Move each refused bug from `UNSEEN` to `REFUSED`, so `just mir2wasm-bugs` keeps checking it.
- **Coverage:** add the five constructs that stop most other functions: closures and other types that `impl` names, `u128`, shifts, `truncating_cast` and saturating arithmetic. Extend the theorem to those that fit, and list the rest as only tested.
- Compile `kuic_base`, and compare it with Rattle's interpreter on all of its inputs, in wasmtime and V8, and with `mir2rs`'s module in size and time.
- Report the lines and the time of the proof, and whether to go on. `mirtext`, the engine and our semantics stay trusted.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
