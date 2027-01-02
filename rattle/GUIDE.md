# Writing native Rattle here

The [`rattle`](../.agents/skills/rattle/SKILL.md) and [`antt`](../.agents/skills/antt/SKILL.md) skills cover syntax, contracts and proof commands. This guide focuses on the native-Rattle designs that keep code small, fast and provable. The complete low-level API and translation table lives in [the feature reference](../.agents/skills/rattle/references/features.md).

Paths beginning with `$R` refer to the pinned checkout at `~/.cache/snek/rattle/<commit>/src/rattle`. Examples here were proved in small crates at the pinned commit. A proof covers Rattle's 64-bit MIR. Generated Rust, LLVM, runtimes and foreign contracts remain tested or conditional as their documentation says.

**Contents:** [Primitives](#primitives-to-reach-for) (`Slot`, linearity, wake tickets, cancellation, ghost state, locks, [low-level helpers](#cores-low-level-helpers), [secrets](#secrets-stay-foreign), [memory](#memory), [lock-free sharing](#sharing-without-a-lock), system calls and foreign calls) · [Patterns](#fast-and-provable-patterns) · [Proofs](#proofs-that-scale) · [Native builds](#native-builds) · [Pitfalls](#pitfalls)

## Primitives to reach for

### Room for values: `std::slot`

`Slot<T>` is a safe `MaybeUninit<T>` with a proof-visible `Option T`. `Slots<T>` is a block of slots represented as `List (Option T)`. Use them for slabs, rings and buffers instead of raw pointers or `Vec<Option<T>>`.

```rattle
let mut slots = Slots::with_capacity(1);
slots.put(0, value);
slots.as_mut_slice()[0].take()
```

`Slot` provides `put`, `get`, `get_mut`, `take` and `clear`. `Slots` provides `at`, `at_mut`, `try_grow` and `into_vec`. `try_with_capacity` reports allocation failure. A slot does not drop its value automatically, so an owner must empty full slots before it is dropped. State which slots are full in a ghost invariant. See [`slab`](slab/src) and `$R/tests/programs/by_hand/slots`.

### Linearity is the default

A type with neither `Drop` nor `Copy` must be consumed. Use that for tickets, guards, replies and other obligations.

```rattle
#[never_panics]
pub fn redeem_all(mut tickets: Vec<Ticket>) {
    while let Some(ticket) = tickets.pop() { ticket.redeem(); }
    tickets.destroy_empty();
}
```

Use `do { ... } finally { ... }` for one cleanup across `?`, `return`, `break` and cancellation. A pattern such as `Some(_x) => unreachable!()` keeps a linear value alive until the abort. Public `mir2rs` exports cannot be linear, so expose a replay or close operation instead. The [feature reference](../.agents/skills/rattle/references/features.md#language-and-ffi) covers dyn values, derives and marker implementations.

### Wakes are tickets

Represent a task by a number and return one linear [`WokenTicket`](wait/src/ticket.rt) for each task that must wake. Pass `&mut Vec<WokenTicket>` through the change, then call `deliver_from` after unlocking. A `Drop` cannot produce tickets, so make the handle linear and finish it with a method that returns them. Rust wrappers can keep one standard `Waker` per number and deliver tickets with the lock open. Use a real `Context` only at the async or foreign edge, in a small function of its own with `panics_only_if { ⊤ }`, called with the lock open.

### Work that can be stopped

Make a receiver linear and give it one `end(self, ...)` for success and every stopping path. State progress in the step contract, not in a comment. A `#[total]` function may still wait forever, so a driver needs a decreasing measure or an explicit cancellation path. See [`cancellation`](cancellation/src) for the same state machine as steps and as an async function.

### Invariants, models and ghost state

A `ghost` field states a fact once for every method. `impl Model` hides representation while exposing the value callers need, and `Seen`, `Half`, `Algebra` and `KeyedOnce` carry facts across ownership or threads without runtime state. `prove!` establishes a fact for the rest of a body. Use `unsafe impl Owns` only when `Slot` and safe ownership cannot express the invariant. See [models and generated proofs](../.agents/skills/rattle/references/features.md#models-and-generated-proofs).

### Locks that can't deadlock

Use `Mutex<T, Leveled>` and `RwLock<T, Leveled>` from the highest level to the lowest. End a guard's scope or call `unlock`, never `drop(guard)`. Take data out, unlock, then wake or call back. A drop that locks declares its `lock_limit`, and each owner of that lock does too. `Condvar::listen` does not promise a wake. Copy [`doorbell`](doorbell/src/sleepers.rt), where a linear duty and a mark make the wake explicit. `std::sync::promise` supplies a total wait when a promise can be kept.

### Collections and numbers

Native `HashMap` and `BTreeMap` keys need their lawful `HashKey` or `OrdKey` contracts. `HashMap::new()` has a fixed seed, so a peer can precompute collisions and force linear-time lookups. `RandomState::new()` is refused by `mir2rs`; take a seed from Rust and tag peer keys with it, as [`moq_data`](moq_data/src/seeds.rt) does. Prefer native `.rt` key types and explicit `keeps_eq`, `keeps_hash` or `keeps_cmp` proofs. Use `checked_` or `saturating_` operations for peer input and `try_from` for conversions. An integer `as` is a proof obligation, as are indexing and arithmetic. `MaybeNan` and `Simd` avoid float-NaN goals. For exact APIs and slice, SIMD, allocation and atomic caveats, read [the feature reference](../.agents/skills/rattle/references/features.md#slices-slots-arithmetic-simd-and-verified-asm-fn).

### Core's low-level helpers

Prefer the safe bulk and SIMD primitives that express the operation directly. `Simd::first_set`, `words::find_byte`, bulk extension and slot moves are useful when a whole run is processed. Slice equality, `[T]::fill`, `with_slots`, `*_nearest` and `FloatCast` each have a clear use case. Keep `asm fn` as a last resort for a complete loop because it needs a separate proof and does not translate through `mir2rs`. `gather`, `masked_load` and `masked_store` remain refused by the current translators. SHA-256 round and schedule primitives have exact FIPS contracts, but measure the end-to-end backend before replacing the scalar `rattle/sha256` implementation. See the [feature table](../.agents/skills/rattle/references/features.md#slices-slots-arithmetic-simd-and-verified-asm-fn) for current support.

### Secrets stay foreign

MIR contracts do not express constant time or the requirement that a write survives optimization. `select_unpredictable` is a branch-prediction hint, not a constant-time primitive. `[T]::fill`, `Vec::clear` and `truncate` do not guarantee that old secret bytes are wiped. Keep secret comparisons and zeroization in Rust using the appropriate volatile write and compiler fence, and inspect the generated machine code. The pinned compiler lacks `zeroize_bytes`, planned for m21 ([kixel-ai/rattle#39](https://github.com/kixel-ai/rattle/issues/39)). Dead-store retention and constant-time behavior remain tested claims.

### Memory

A no-panic proof permits an allocation abort and says nothing about retained bytes. Bound peer-controlled growth with an invariant or a caller precondition. Use `specs/Allows.antt` to distinguish `no_more`, `fallible_allocations` and `allocations`; the longest call path wins. Prefer `try_push`, `try_reserve_exact`, `try_extend_from_copies` and `Slots::try_with_capacity` where memory pressure must become an error. `VecDeque` and `HashMap` have no fallible form in the pinned library, so keep them out of paths that promise no abort. Reuse scratch vectors, reserve once and use `Vec::zeroed` only when its abort behavior is acceptable. See [`slab`](slab/specs/Allows.antt) for an allowlist.

### Sharing without a lock

Prefer one owner. Where a reader and writer cannot share one owner, exchange whole values so a shared place is never empty. Put a `Seen` key beside the value and use a `history::Ledger` when a reader needs to know what a writer published. `KeyedOnce` and per-writer counters are often simpler and cheaper than a shared counter. `Relaxed` has stronger semantics in Rattle and `mir2rs` than in Rust, so document the required order and measure on each target. [`lock_free`](lock_free) contains the proved ring pattern and its tested concurrency model.

### System calls and foreign calls

`specs/Allows.antt` names permitted calls, while IO clauses state their order, arguments and answers. An `Allows` list passes over a function with IO clauses, so put the permitted call names in the IO claim itself. Keep locks and callbacks out of functions whose claims describe IO. Make descriptors linear with an explicit `close(self)`. `std::os::linux`, `io::send_message` and `Signals` have IO contracts; `std::net` and `Resolver` do not.

For a library that C calls, write each export as an ordinary function, declare each C import in an `unsafe extern "Rattle"` block, provide its model in the program, and list the imports and exports in `[c]`, and record C's contracts in `imports.axioms`. The model program needs no axiom in its proof. For a native program that calls C or Rust, use `[foreign]` and list its verdict axioms explicitly. Test each premise independently and name every axiom in the verdict. Prefer generated `snek ffi` bindings over hand-written FFI glue, and keep callbacks, `dyn` values and host IO at a thin boundary. See [`native_ffi`](native_ffi/README.md#foreign-calls) and [`c_abi`](c_abi/README.md#a-library-that-c-calls).

## Fast and provable patterns

- **Split and join.** `split_at_mut` gives disjoint halves without a copy. State a chunk invariant, prove the halves once and reuse it for buffers and parsers. [`zlib`](zlib) demonstrates the shape.
- **Guess, then check.** Let a search or heuristic return a candidate with bounds only. A narrow sink checks validity under `requires` before emitting it. The fast path can be wrong without changing the theorem.
- **Keep rare cases cold.** Put fix-ups in `#[cold] #[inline(never)]` functions. Copy fields of `&mut self` to locals before a hot loop and write them back after it.
- **Compose numerical error.** For floats, define a tolerance model, prove one lemma per operation and test extreme inputs. Use `Simd` and arrays of lanes instead of assembly when the same contract can describe both.

## Proofs that scale

Split crates near 1,000 lines and keep large definitions `unfoldable`. Label every loop and give it a decreasing measure. Put mathematics in lemmas that cite no goal, then add those lemmas to `default_tactic`. Use `abbrev pub` only when callers need the body. When a goal over a record is large, prove fields independently with `grind default_tactic`. Start final proofs without an AnTT cache. The detailed workflow and limits are in [`references/large.md`](../.agents/skills/rattle/references/large.md).

For translation, use `just mir --upload CRATE` after a changed Rattle crate. `mir2rs` carries layout, fixed-width loads, SIMD and inlining, but does not carry `&mut` uniqueness as an LLVM alias promise. It refuses threads, dropping thread locals, files, network and other system calls. `usize::MAX` also refuses wasm32 and other 32-bit builds because the MIR value is 64-bit. Write a target-sized bound such as `u32::MAX as usize` or avoid the value. Check every translated function against Rattle's interpreter and keep SMT validation and runtime tests in their own verification tiers.

## Native builds

Rattle's own built-in verified machine-code backend (`x86-model`) targets x86-64 Linux, while `snek`'s `mir2llvm` backend compiles portable 64-bit MIR to native libraries (64-bit Linux, Apple, Android, Windows x64/ARM64), hosted executables (x86-64/ARM64 Linux, ARM64 macOS), and WebAssembly (`wasm32`, using runtime 32-bit overflow checks since Rattle's proof covers 64-bit MIR), and `mir2rs` targets Rust crates. Measure the final generated native, LLVM, or Rust artifact for a performance claim, since proof results and backend optimizations are separate. Start with algorithm and layout, then allocation and branches, then SIMD and threads. Profile-guided and whole-program builds can change speed without changing a theorem. Record the target, workload and command beside a durable result. Native tools such as stack and trace reports are tested observations, not proofs. `just rs-bench` and `just bench` provide the supported measurements.

## Pitfalls

| You write | What happens |
| --- | --- |
| `Some LIMIT ↦ ⊤` in a clause | `LIMIT` is a fresh variable. Match `result ≡ Some types.LIMIT`. |
| `a - b` on `ℕ` | It saturates at zero. State `b ≤ a` too. |
| `a+b` or `[1, 2]` in AnTT | They are parsed as one name or one token. Write `a + b` and `[ 1, 2 ]`. |
| `Box<dyn Trait>` in `#![never_panics]` | A call or drop may panic. Put the trait below the proving crate and give the boundary an explicit panic contract. |
| `#[never_panics]` on a generic function | Every bound method inherits the no-panic obligation. State `panics_only_if { ⊥ }` when it calls none. |
| A captured `&mut` in an iterator closure | The proof loses the borrow. Use a `for` loop. |
| `Relaxed` | Rattle and `mir2rs` give it acquire-release semantics, which can cost more on ARM64. |
| `==` on a dialect type | The proof learns nothing of the result. Use `cmp` or `matches!`. |
| A linear type in a `mir2rs` export | It is refused. Export an operation that consumes or replays the state. |
| An old AnTT cache | It can make a false statement pass. `just prove` starts each step without one. |
| An edit in `rattle/` | `just mir` records source hashes. Run `just mir --upload CRATE` again after fixing the edit. |
