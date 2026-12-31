# Writing native Rattle here

What the [`rattle`](../.agents/skills/rattle/SKILL.md) and [`antt`](../.agents/skills/antt/SKILL.md) skills leave out: which primitives to reach for in place of a Rust port, and how to make code both fast and provable. Read those first for syntax, invariants and goals.

Paths that start with `$R` are in the pinned checkout, `~/.cache/snek/rattle/<commit>/src/rattle`. Each Rattle block here was proven once, inside a small crate at the pinned commit, and no test repeats that.

**Contents:** [Rust dialect first](#port-in-the-dialect-of-rust-first) · [Work order](#work-in-this-order) · [Primitives](#primitives-to-reach-for) (`Slot`, linearity, wakes, cancellation, ghost state, locks, collections, numbers, [low-level helpers](#cores-low-level-helpers), [secrets](#secrets-stay-foreign), [memory](#memory), [lock-free](#sharing-without-a-lock), syscalls, foreign calls) · [Fast & provable patterns](#fast-and-provable-four-patterns-from-rattles-examples) · [Scaling proofs](#proofs-that-scale) · [Native builds](#native-builds) · [Pitfalls](#pitfalls)

## Port in the dialect of Rust first

`just migrate FROM TO --rust` keeps a Rust crate nearly as it is, in `.rt` files with `#![dialect(Rust)]`, and proves it memory-safe with no proof written. Of the 19 files in moq that use only `std`, that took 17 with no edit, where plain `just migrate` took 3. [`moq_priority`](moq_priority) is one such port. Then tighten it:

1. **Import what has laws.** `use std::lang::rust::native::{BTreeMap, HashMap, Ord, ..}` gives native Rattle's in place of the loose ones, whose methods may all panic. In one file that cut the goals under `#![never_panics]` from 54 to 14. A hand-written `Ord` or `Eq` then owes its laws.
2. **Put `#![total(derives)]` on the crate,** and `#![never_panics]` once its goals close.
3. **Add `#[total]`, clauses and ghost state** to one function at a time. Native crates can call the module all along.

- **Move one child module back with `#![dialect(Rattle)]`** where a trait needs ghost members. Siblings keep their inherited dialect.
- **The first verdict is only memory safety.** Overflow, a bad index and `unwrap` on `None` panic, a cast truncates, and a loop may never end.
- Use `.rt` and not `.rs`, which can hold no contract, and which `mirtext` doesn't read. Keep the crate's root to `mod` lines, since a root in the dialect counts as doing any IO.
- The dialect costs nothing at run time: `ledger.rs` came out within 2% of native Rattle, in instructions of our Rust, and [moq's `priority.rs`](moq_priority/README.md#priority-queue) took 8 to 22% fewer than moq's own. It first took 24 to 59% more, all in one loop, so count that before you blame the dialect. `.enumerate().skip(n)` steps through what it skips, and `extend` with an `Option` reserves even for a `None`.
- **What such a port still costs is its invariant.** Under `#![never_panics]`, `priority.rs` and its first stand-ins left about 45 goals in 20 functions, and closing them took 3,100 lines of specifications and proofs for 1,200 of source. Nearly all of that is what the list, the set and the slab keep true, which native Rattle would owe as well. The dialect itself only cost native `Ord`, `BTreeSet` and `KeyedMutex`, a search of our own, and `cmp` in place of `==`, which says nothing of its result there.
- **Keep a `Waker` out,** as [below](#wakes-are-tickets). The port had stand-ins for `Waker` at first, and each function that used one had to be let panic.
- **Prove it without its `main.rt` too,** if another crate may use it. The laws of its own `Ord` belong in `specs/Lemmas`, as `crate.impl_proofs` exists only in a program, and an `impl Drop` without a body needs `#[partial]` under `#![total(derives)]`.
- **Keep `#[derive(thiserror::Error)]`,** and pass `--dep rattle/thiserror`. [It](thiserror/src/lib.rt) takes `#[error(..)]`, `#[from]` and `#[source]` as they are, but no `#[from]` on a field with a name, and no field named by `.0` after the text. Outside the dialect, the type also derives `Drop`.

## Work in this order

1. **Write the contract and the plainest version.** That is your oracle.
2. **Run, test and time it unproved.** `just prove --unproved path/to/bin` writes `.tmp/proofs/NAME-unproved`, which runs by `rattle/sandbox.sh --offline --proofs /proofs/NAME-unproved`. Such a build checks no index and no overflow, so a wrong one is undefined behavior and not a panic. A run that doesn't crash shows nothing about them: assert each `requires` that you plan.
3. **Write the fast version under the same contract,** and compare the two. Check first that your random input reaches the new code: plant a mistake there and see it caught.
4. **Prove once the code's shape holds still,** since each edit renames goals. `just check CRATE --only FUNCTION` tries one function in seconds and proves nothing. `just prove CRATE` gives the verdict. A new crate needs a [`snek.toml`](../docs/proving.md#a-crates-snektoml) with the crates that it uses, and `[rs]` if Rust is made of it. Then `just mir CRATE` writes what git has of its MIR, and `just upload CRATE` uploads the rest. Verify behavioral parity against the original crate and Rattle's interpreter rather than writing proof-contract mutant runners.

**Rattle's optimizer isn't what ships.** `mir2rs` hands MIR to `rustc`, so time the final claim on the generated Rust, as `just rs-bench` does. What carries over, and what doesn't:

| Carries over to our Rust | Doesn't |
|---|---|
| Data layout, fewer branches, fixed-width loads, `Simd`, no bounds checks | A `&mut` that is unique: MIR passes raw pointers, so LLVM can't assume that. Copy fields to locals, and look a thing up once: [that gave more](moq_track/README.md#what-each-lever-is-worth) than `noalias` could |
| `#[inline]`, `#[inline(always)]`, `#[inline(never)]` and `#[cold]` | |

`mir2rs` also refuses to spawn a thread (so `thread::join` and `Promise::spawn` too), a `std::thread_local!` whose value has a drop (in a crate that Rust calls), files, the network and other system calls. Keep those in Rust.

**`usize::MAX` stops a build for wasm32 and other 32-bit targets,** as the MIR has it as 2^64 − 1. Write `u32::MAX as usize`, or do without.

## Primitives to reach for

### Room for values: `std::slot`

`Slot<T>` is a `MaybeUninit<T>` in safe code, with no flag. A contract sees `Option T`, so "is it full?" is a proof and not a branch. `Slots<T>` is a heap block of them, seen as `List (Option T)`. Use them for slabs, rings and buffers instead of raw pointers or `Vec<Option<T>>`.

```rattle
let mut slots = Slots::with_capacity(1);
slots.put(0, value);
slots.as_mut_slice()[0].take() // a second `take` is refused: `IsFull` is open
```

- `put`, `get`, `get_mut`, `take`, `clear` on a `Slot`; `put`, `at`, `at_mut`, `try_grow`, `into_vec` on `Slots`. `Slots::try_with_capacity` gives an `Err` where `with_capacity` aborts. `try_grow` counts as `allocations`, so under `fallible_allocations` move to a new block.
- `slot::move_within` is `memmove`. `slot::with_slots` lends a full `&mut [T]` as slots, which the closure has to fill again. `slot::empty_array()` needs no heap.
- **It never drops a value.** Whatever is full when it goes away leaks, and Rattle proves that, as a leak is safe. So give the owner a `Drop` that empties it by a method whose `ensures` says so, as [`Chunks`](kuic_sent/src/chunks.rt) has, and run AddressSanitizer on inputs that end with full slots.
- Say which are full in a type invariant, such as `ghost packed: { len ≤ 8 × specs.AreFullIn slots 0 len }`. An invariant that mentions a `T` also owes `NAME-is_parametric`. Copy `$R/tests/programs/by_hand/slots`.

### Linearity is the default

A type with neither `Drop` nor `Copy` has to be used up, so a lost ticket, guard or reply doesn't compile. That is a proof for free: leave `Drop` off whatever mustn't be forgotten.

```rattle
#[never_panics]
pub fn redeem_all(mut tickets: Vec<Ticket>) {
    while let Some(ticket) = tickets.pop() {
        ticket.redeem();
    }
    tickets.destroy_empty();
}
```

- **Use `do { … } finally { … }` for one cleanup across `?`, `return` and `break`.** Keep the linear token live until cleanup consumes it. A panic aborts before cleanup. For `dyn` openings, derives and marker impls see [Language and FFI](../.agents/skills/rattle/references/features.md#language-and-ffi).
- Plain data takes `#[derive(Drop)]`, which asks `T: Drop`. `#[derive_where(Drop)]` doesn't, as for a `PhantomData<T>`.
- `fn drop(&mut self);` with no body drops the fields, and a pattern can still take the type apart. A real body rules that out.
- `for` drops its iterator, so take linear items by `while let`.
- `Some(_) => unreachable!()` loses a linear value. Write `Some(_x) => unreachable!()`.
- Safe Rust can forget anything, so `mir2rs` refuses a public linear type. Use it inside, as [`wait`](wait/src/ticket.rt) does.

### Wakes are tickets

**Let a change give a [`WokenTicket`](wait/src/ticket.rt) for each task to wake,** and let its caller deliver them. A `std::task::Waker` runs its executor's code behind a `dyn`, of which nothing is known. So what wakes, clones, compares or drops one may always panic, isn't proven to end, and has none of its other panics checked.

- **Keep a number where moq keeps a waker.** Taking it out of the table and making its ticket are then one step, which [a count](moq_priority/specs/Wakes.antt) can prove: tickets and parked entries of a number add up to what they were.
- **Pass `&mut Vec<WokenTicket>` down,** so that a change allocates nothing once it has grown. Deliver with `deliver_from`, after you unlock.
- **A `Drop` can't give tickets.** Make the handle linear, and end it by a call that takes them.
- **For Rust,** export a type that keeps the tickets and has `pop_woken`, as [`moq_priority`](moq_priority/src/export.rt) does. A safe wrapper has the lock and one `Waker` for each number, and wakes and drops them with the lock open. It is only tested, so keep it small.

**Only the standard waker will do** where you implement or poll a `Future` of others, as an `async fn`, `select!` or a foreign socket does. Its `Context` holds a `Waker`, and there is no number to keep. Do that at the edge, in functions of their own with `panics_only_if { ⊤ }` and the lock open.

### Work that can be stopped

[`cancellation`](cancellation/src) has one receiver as steps and as an `async fn`. [We keep the steps](cancellation/README.md#cancellation).

- **Make the state linear, with one `end(self, ..)`** for success and for every way to stop. Then nobody can forget to clean up, not even by `mem::forget`. A `Drop` or a `canceled` clause misses that.
- **State progress, or a stuck session passes.** `#[total]` says that a step ends, and not that it did something. Let "more" promise that it took all bytes, that there were some, and that it still lacks some:

```rattle
ensures progress {
    result ≡ types.steps-Step.More
    → (self.new.have ≡ self.old.have + length bytes.now) × (0 < length bytes.now) × (self.new.have < self.new.need)
}
```

- Then the driver can promise a result once it had more turns than some measure of its input. That is a loop invariant on a sum: the measure now, plus the turns at the start, is at most the measure at the start, plus the turns now.
- **No clause can say that a future is ever ready.** One that waits forever is proven `#[total]`, whatever its `ensures`.
- If you do write an `async fn`, give it a `canceled` clause, and **take the guard as an argument.** Before the first poll none of its body runs, so a guard that the body makes isn't there yet. `#[linear]` in front of it allows linear values across an `await`, but then nothing can drop it.

### Borrows and what a clause sees

| Where | `xs: &T` | `v: &mut T` |
|---|---|---|
| Clause | `xs.now` | `v.old` at the call, `v.new` when the borrow ends |
| Invariant | `now.xs.now` | `now.v.old` is the current value, `now.args.v.old` the one on entry |
| Measure | `now.xs` | `now.v`, the current value |

`v.new` is a prophecy: a callee that returns a `&mut` into `v` says what `v` ends as in terms of what that one ends as.

### Invariants, models and cuts

- A `ghost` field states a fact once, and every method may assume it. Prefer it to repeating a `requires`, and `mir2rs` can export such a type where it refuses a `requires`.
- `impl Model` hides the fields behind the value that callers reason about. Forget a cache or hint only if derived comparisons and hashing can do without it. Supply `NAME-fields` to recover fields, and `ghost facts` for properties that callers need without opening the type. See [Models and generated proofs](../.agents/skills/rattle/references/features.md#models-and-generated-proofs).
- `#[keyed_by(Trait)]` lets a ghost field cite the members of a bound, as in `#[keyed_by(Ord)] struct Heap<T: Ord>`.
- `prove! { l + r < 256 };` proves a fact once, in the body, for all later goals. It never runs.
- `unsafe impl Owns` gives raw memory a meaning, and needs a proof by hand. Try `Slot` first.

### Ghost state

All of it takes no room and does nothing at run time.

| Type | For |
|---|---|
| `std::cell::Seen<T>` | A snapshot. After `Seen::of(&x)`, its `.1` is what `x` was, also in an invariant. |
| `std::algebra::Half` | Two halves that agree on a number. Keep one under a lock and one outside, and the outside knows a fact about the locked value. |
| `std::algebra::{Algebra, Element}` | The same for an algebra of your own, such as a log and its prefixes, which [`history`](history/src/lib.rt) has for any item |

A contract sees nothing in a `Cell`, a `RefCell` or a plain `Mutex`. `KeyedCell<T>` and `KeyedMutex<T>` keep a `HasKey` key of their value the same, which a contract does see. `KeyedMutex` has only `with`, which is `#[partial]`, and no level. So nothing that locks through it is proven to end: prefer one owner, and a lock around it in Rust.

### Locks that can't deadlock

```rattle
pub fn bump() -> u32
    total_if { 1 < this-call.lock_limit }
    panics_only_if { ⊥ }
{
    let count = Mutex::with_level(0u32);
    let mut guard = count.lock();
    *guard = guard.wrapping_add(1);
    guard.unlock();
    count.into_inner()
}
```

```antt
abbrev pub bump {𝓁} : bump-given {𝓁}
bump = record { with_level-count-ghosts = record { level = some 0 } }
```

- `Mutex<T, Leveled>` and `RwLock<T, Leveled>` are taken from the highest level to the lowest. A call while one is held has to be total.
- **Never `drop(guard)`.** Through that bound it pays no debt, and `owes_nothing` stays open. End the scope, or call `guard.unlock()`, which only a `Mutex`'s guard has.
- Nothing is poisoned: `lock()` gives the guard and a thread's `join()` its value, with no `unwrap()`.
- Take what you need, unlock, and only then wake or call back.
- **A drop that locks says so,** as in `fn drop(&mut self) total_if { 4 < this-call.lock_limit };`, and so does each type that owns one. Then dropping the last `Arc` under that lock is refused. Put each lock's level in a `ghost` field, and `auto` does the rest.
- `Weak::upgrade` isn't total, so call it under no lock with a level. Under one, keep an `Arc` to a part that has no way back, and prune by `strong_count`.
- **`Condvar::listen` lets a stuck program pass.** It is what a lock with a level allows: `listen()` under it, `unlock()`, and `wait()`. But no contract says that anyone notifies. So copy [`sleepers.rt`](doorbell/src/sleepers.rt), where only a mark gives a `Listener` and clearing the mark gives a linear `Duty` to wake, and state as an invariant that nobody is marked while there is news. It doesn't prove that the notice goes to the right `Condvar`, so keep one for each lock. A linear value doesn't fit in a type with `Drop`, so it lies in a `Slot` beside its flag.
- **To see that a wait is proven, delete the wake.** If it still proves, the contract says nothing.
- `Condvar::wait` is never total. `std::sync::promise` is: `with_brand` gives a `Brand`, and `Condvar::promise` a `Promise` that has to be kept, a `Waiter` to sleep on and a `Flag` for the lock. Copy `$R/tests/library/promised`, or [`reply`](reply/src/main.rt) for `Promise::spawn`. That starts a thread and leaks a `Condvar` each time, so use `thread::join` where the caller can wait. [What each costs](doorbell/README.md#what-is-worth-using).
- A helper may take a guard and unlock it, with `#[partial]` and `spec { λ run. releasing (..) (λ _ guard. guard.debt) run }`, but not in a crate with `#![never_panics]`. One that returns a guard needs a proof by hand.

### Collections and lawful traits

- Look-ups take `K: HashKey<Q>, Q: HashQuery` or `K: OrdKey<Q>, Q: OrdQuery`, with a sized query such as `&str`, in place of `Borrow<Q>` and `Q: ?Sized`. Your own keys owe `keeps_eq` and `keeps_hash`, or `keeps_cmp`.
- To know which entry `range(..=k).next_back()` or `range(k..).next()` of a `BTreeMap` gives, call `at_or_before` or `at_or_after` of [`rattle/rangemap`](rangemap/src/one_sided.rt), or cite `yields_before` or `yields_after`. `auto` proves that such a range never panics. If its `-ends` goal is open, the key's derived `Ord` isn't `#[total]`: put that on the type. If an `is_backward` goal is, `one_sided` in the `default_tactic` proves it.
- **`HashMap::new()` has a fixed seed, so a peer can flood it.** `RandomState::new()` makes a system call, so it is `#[unconfined]` and `mir2rs` refuses it. A `BuildHasher` of your own that calls `DefaultHasher::new_with_keys` compiles, but `HashMap`'s contracts then say nothing: they ask that all hashers of a type give a key the same number. So take the keys from Rust, and look up a tag that they made: copy [`SeededState` and `Tagged`](moq_data/src/seeds.rt).

```rattle
let seeds = SeededState::new(key0, key1);
let mut index: HashMap<Tagged<Vec<u8>>, usize> = HashMap::new();
index.insert(seeds.tag(key), node);
```

- **A type that is a key has to come from native `.rt`,** also in a stand-in for a dependency: the dialect of Rust derives a loose `Ord`, which native `BTreeMap` and `BTreeSet` refuse. `Debug` of these two is `#[partial]`, so a derived `Debug` over one leaves a goal open under `#![never_panics]`.
- A written `Eq`, `Ord` or `Hash` proves its laws. `impl Ord for T as ByX` is a second order for one type, with no newtype.
- Generic `clone()` says nothing by default. Add `ExactClone`, or for `Copy` types call `extend_from_copies` and `resize_with_copies`. `extend_zeroed` can skip the `memset`.
- `core::slice::pairs_mut` lends the values and shows that the keys stay. `core::slice::chunk_at_mut` lends `N` items as an array. (`chunk_at_mut` isn't in `std::slice`.)
- For filtering in place, `alloc::Gap::whole(vec)` puts the input in the middle. Keep or drop each first element, then `close()`. For overlapping copies, fills and sorting with caller-owned scratch see [the slice helpers](../.agents/skills/rattle/references/features.md#slices-slots-arithmetic-simd-and-verified-asm-fn). `sort_heap` expects a heap.
- Mark a trait's provided method `final` if no impl overrides it. Otherwise each impl proves it again.

### Numbers

- **An `as` between integers never truncates. It is a goal that the value fits.** The default tactic closes a widening `as` and a masked `(x & 0xff) as u8`. For the rest use `cast_signed` and `cast_unsigned` for a change of sign, `to_be_bytes` for bytes, and `try_from` for input.
- `+`, `-`, `*`, `<<`, `/` and `[i]` are goals too. For input from a peer, use `checked_` or `saturating_`, or parse once into a type with the bound as an invariant.
- Each operator on an `f32` or `f64` owes that the result isn't a NaN, even `x * 2.0`. `MaybeNan<f32>` and `Simd<T, N>` (up to 64 lanes) owe nothing: integer lanes wrap, and float lanes may be NaN. An integer lane's `/` or `%` by zero still panics.
- `exp2_nearest`, `log2_nearest` and their kin give the nearest float, so the answer is the same everywhere. `cbrt_nearest` takes 1.6 times the instructions of glibc's `cbrt`, and about as many with FMA.
- **`cos`, `ln`, `exp`, `log10`, `acos` and `powf` on an `f64` use `mul_add`, which wasm32 has no instruction for,** even with `+simd128`. The contracts and the interpreter's answers count on its single rounding, so no translator splits it: `mir2rs` writes Rust's `mul_add`, a software `fma` there, and `mir2llvm` [refuses it for wasm32](../docs/mir2llvm.md#what-it-refuses-at-32-bits). One `cos` per rotation made `fma` [13% of a CELT decoder's samples](https://github.com/kixel-ai/snek/issues/608). Where a hot wasm32 path needs less, such as an answer rounded to `f32` on a bounded domain, write a polynomial for that domain with `*` and `+`, and state its error bound. See `$R/tools/float-constants` for fitting coefficients and [Tracking](../.agents/skills/rattle/references/lemmas.md#track-cancellation-across-operations) for rounding errors that cancel.

### Core's low-level helpers

What each gave through `mir2rs`, in instructions on SSE2, beside the plainest Rattle. [The experiments](https://github.com/kixel-ai/snek/blob/adc3fb55dae9e1c1d8718bcff135cd8162edac14/rattle/kernels/src/helpers.rt) was measured once, at one commit.

| Helper | Use it? |
|---|---|
| `Simd` with `first_set`, to find a pattern of a few bytes | **Yes.** A start code after 30,000 bytes takes 23,534 instructions and not 110,375 ([`rbsp`](https://github.com/moq-dev/kodecs/blob/b1bdd46b74bd151ac62ec91a73fdcd7dbb747470/rattle/rbsp/src/start_code.rt)). Compare a chunk at each offset, `&` the masks, and leave the last bytes to a loop. **It needs vector registers:** on wasm32 without `simd128` it takes [1.4 to 2.2 times the loop's cycles](https://github.com/kixel-ai/snek/blob/65bdc95e46fbc5c814e98677200a03c19e1af860/rattle/rbsp/README.md#whole-streams) |
| `words::find_byte`, `rfind_byte` | **Yes, for one search:** 478 and not 8,439 for 1,200 bytes. **Not in a loop that goes on after each hit,** since a peer can make every byte one: that takes 6 times the plain loop's instructions, and 17 times its time. `str::find(char)` has it already |
| `extend_from_copies`, `extend_from_slice`, `slot::copy_from`, `clone` | **Yes,** and never a loop of `push`: 546 and not 12,396 for 1,200 bytes. These reach `clone_in_bulk` by themselves |
| `slot::move_from` | **Yes,** to move a run of slots: 172 ns and not 585 for 1,200 words, [each with one more copy](https://github.com/kixel-ai/snek/blob/3906eab8eac1d37fc80457be82ec66df69ac56ea/rattle/kernels/src/slots.rt) |
| `fill_in_bulk`, `with_slots` | **No need to call them:** `[T]::fill` has both, and takes 1,541 instructions where a loop takes 1,557, as LLVM makes the same of it |
| `==` on slices | **Yes:** it reaches `eq_in_bulk` by itself, which takes 60% of a loop's instructions, and a sixth with AVX2 |
| `*_faithful` on lanes | **Only with FMA:** ARM64, native Rattle, or x86-64 with `+fma` or, on a CPU that has it, with [`avx2 = true`](../docs/simd.md#avx2-and-fma-in-a-build-for-any-x86-64) in the crate's `snek.toml`. Else it is slower than one scalar call for each lane. It doesn't build for wasm32 or another 32-bit target ([the numbers](loudness/README.md#loudness-and-the-low-level-helpers)) |
| `*_nearest` | **Only where every machine has to give the same bits,** as in `kongest` |
| `FloatCast` | **Yes, for Rust's `as` from a float.** It isn't faster |
| `carrying_mul` and its kin | For clearer contracts. `u128` takes the same instructions |
| `lowest_one`, `highest_one` | **Not in a hot loop:** a walk over set bits takes a third more than with `trailing_zeros` and a test for 0 |
| `get_disjoint_mut` | **For its proof, not for speed:** 27% more than `split_at_mut` for two items |
| `NonZero<T>` | For the size of an `Option`. A proven divisor has no check to save |
| `are_bytes` | For a proof that needs `< 256`. It runs nothing |
| `select_unpredictable` | **No:** the same instructions as an `if` in the loop that we tried. `mir2rs` makes Rust's own of it, and Rattle's compiler an ordinary `if` for now. **Never for a secret:** [it is a hint](#secrets-stay-foreign) |
| `asm fn` | **No, unless `Simd` can't say it.** The same loop was no faster by hand, needs a proof of its own, doesn't translate, and can't be in a program whose MIR we write. That rules out BMI2 and AVX-512 for our crates too, so we didn't time those |
| `std::simd::sha256::{rounds, schedule}` | **Available for the exact primitive:** each call computes four rounds or four schedule words with an exact FIPS 180-4 contract. `mir2llvm` selects SHA-NI or SHA2 only when the target explicitly enables those features. Keep the state in `u32x8`, pass four schedule words plus their constants in `u32x4`, and use `u32x16` for the rolling schedule window. The pinned Rattle x86-64-v3 backend and the default hosted ARM64 backend use ordinary instructions, so keep `rattle/sha256` scalar until a shipped backend makes the end-to-end runner faster ([measurements](sha256/README.md#compiler-hashing)). |

MIR also has `carryless_mul`, `bit_deposit`, `gather` and `masked_load`. `core` exposes the first two families and `sha256_*` through safe contracts. `gather` and `masked_load` remain unavailable. The SHA-256 contracts establish FIPS 180-4 values, with no timing or constant-time claim.

### Secrets stay foreign

MIR can't say that code takes the same time for all inputs, or that a write has to happen. No contract sees either, so a proof holds without them.

- **`select_unpredictable` isn't constant-time.** It becomes LLVM's `select` with `!unpredictable`, a hint about branch prediction, and LLVM may make a branch of it. Compare tags and tokens in Rust that is made for that, as [`is_same`](../stand-ins/src/provider.rs) is, and look at its machine code.
- **`[T]::fill` doesn't wipe.** `Bulk::Fill` becomes a `memset` that isn't volatile, so LLVM drops it if nobody reads the bytes again. Wipe in Rust, with `write_volatile` and a `compiler_fence`, as [`PacketKey::seal`](../native/src/tls.rs) does.
- **`Vec::truncate` and `clear` leave the bytes in the spare capacity.** Check what can fail before you copy a secret, as [`seal`](native_crypto/src/packet.rt) does.

### Memory

A proof of "never panics" still allows an abort when an allocation fails, and says nothing about how much is held.

- **State who bounds what a peer grows.** A crate that keeps something for a peer says so in a contract: an invariant with its own limit, or a `requires` that its caller has to meet. This matters more than a failed allocation, and a comment isn't enough.
- **`specs/Allows.antt` has Rattle prove what a function may do.** `no_more` is no heap at all, `fallible_allocations` never aborts for memory, and `allocations` may. The longest path wins. Set the default `""` to `no_more` for one `just check CRATE`, and it lists each function that may allocate. [`slab`](slab/specs/Allows.antt) shows the form. A list doesn't change the MIR, but it changes `sources.sha256` of each program that uses the crate.
- **A new parser can have `no_more` for all that it reads,** with no proof to write, if it is laid out for that. Put `read` and `write` in two traits: a generic function may do all that any method of its bounds may, so reading a pair `(A, B)` counts what `write` does. Keep an IP address as bytes, as `std::net` only promises `allocations`. `kuic`'s codecs do neither, so just the leaves of theirs could have it.
- **To give an error instead of an abort**, use `try_push`, `try_extend_from_copies` and `try_reserve_exact`, and pass it on. Make each `ensures` hold only if `result ≡ Ok tt`. In the generated Rust these give the error too, where `push` calls `std::process::abort()`. It isn't free: 40% more instructions for a QUIC header, and about 1% for `slab`. `VecDeque` and `HashMap` have no such form in the pinned Rattle. [Our fork has one](https://github.com/kixel-ai/rattle/issues/3), which waits for a new pin, so until then keep both out of code that mustn't abort. Nor has `Vec::zeroed`, so copy `zeroed` from [`slab_store`](slab_store/src/store.rt) with [its proof](slab_store/proofs/Zeroed.antt).
- **`Vec::zeroed`** is right for a large buffer, or one that is only partly used: with a tenth of it written, it took half the instructions of `try_resize` at 64 KiB, and far fewer page faults at 8 MiB.
- **Reuse a scratch `Vec` with `clear()`, or size it first.** For 4 items, a `Vec` that grows took 281 instructions, a sized one 259, `arena::local::Arena` 187 and a reused `Vec` 130. For 300 items, the last three are within 3%.
- `arena` is always in scope alongside `core` and `std`, and its name is reserved. Use `arena::Arena::new_in(bytes, Global)` for shared scratch or `arena::local::Arena` for one thread. Allocate a `Vec` or `Box` with `&*arena` and reclaim every block with `arena.reset()`. The [portability fixture](mir2rs_portability/src/main.rt) proves `limited_to no_effects` for shared `try_push` and local `push_within_capacity`. Reserve the local vector before that call.
- `bump::PerThread` stays unbundled. It calls `map_pages` and never frees pages. `std` already uses `heap::Heap`. Use `std::thread_local!` since `access::thread_local!` is out of scope.

- **A `static`'s initializer may contain loops.** The compiler evaluates it, and a proof sees only the final value.
- **A limit counts what a callee may do, not what it does.** `Box::{into_raw, from_raw}` and `Arc::ptr_eq` never allocate, but are limited to `allocations`, which allows waits too. `mem::forget` counts what the drop would do. Under `no_more`, keep the value in a `Vec` of one, whose `into_parts` and `from_raw_parts` are free of that, call `mem::forget_linear`, and tell two owners apart by a ghost name and not by `ptr_eq`.

### Sharing without a lock

Prefer one owner. Where a thread may never wait, or many read what one wrote, [`lock_free`](lock_free) has what worked, and the [README](lock_free/README.md#without-a-lock) what each costs.

- **Never leave a shared place empty.** Let both sides only swap, each a value of its own. Then the invariant of the `AtomicPtr` is that it owns a value, `keeping_only_latest` proves the swap by hand once, and all above it is safe code.
- **Say what must not change by a ghost key.** What comes out of a swap is any value that was put in, so its contract can only say that the first field is the same. Put a `std::cell::Seen` there.
- **To show that a reader gets what a writer wrote,** give the writer a `history::Ledger` and each message a `Seen` of it. `Ledger::covers` then says that what was seen is how the log starts. It says nothing of what never arrives: test that with `loom`.
- **Derive once, and prove that it fits.** `KeyedOnce<K, T>` with `Suits` holds only what suits its key, as in [`Derived`](lock_free/src/derived.rt). `set` gives the value back while another thread stores its own, so use that and don't wait.
- **Give each writer a count of its own,** and have the reader add them up. With 4 threads that is over 100 times cheaper than a `fetch_add` that they share.
- Write the order that you need, though Rattle makes `Relaxed` stronger: that is what a port to Rust would copy. On ARM64 the stronger one costs a writer about 3 ns, and a load nothing.

### Non-advertised low-level features

Before reaching for a `Mutex`, `unsafe`, or foreign glue, check [`.agents/skills/rattle/references/features.md`](../.agents/skills/rattle/references/features.md) for the full table of low-level Rattle primitives (`Atomic<T>`, `KeyedOnce`/`SetOnce`/`TakeOnce`, `specs/Allows.antt` OOM-abort freedom, fallible/arena allocators, slice/bulk/math helpers, proof modularity, and native-only `asm fn`, linear `Future`s, and `std::os::linux` syscalls) with exact APIs, caveats, and `mir2rs` support.

### Which system calls, and in what order

`specs/Allows.antt` lists the calls that a function may make, in any order. Clauses about IO say more: the order, the arguments and the answers. [`native_relay`](native_relay/specs/Lib.antt) has both, and [`lockdown`](lockdown) is the smallest example.

```rattle
#[partial]
#[unconfined]
pub fn run(files: Files, mail: &Mail) -> &'static str
    requires io { io.old ≡ [] }
    always io { specs.Own specs.LocksFirst io.log }
```

- For a clock error use `Instant::try_now`. `env::try_args` copies arguments and checks UTF-8. `env::var_bytes` borrows bytes. For IO proofs use `prove! { io.now ≡ io.old };` where the trace must still be unchanged, and [check `main-guarantee`](../.agents/skills/rattle/references/features.md#models-and-generated-proofs) against the intended claim.
- **`Allows` passes over a function with clauses about IO.** So put the list of names into the claim itself.
- **With `#[unconfined]`, Rattle proves the function twice,** as `run` and `run-io`. Threads call the first, and only the crate's theorem has the second. Without it, only one thread can call the function.
- **Write the claim as a function on the list of calls,** which computes. Prove one lemma for one more call, and add it to the `default_tactic`. Then each call closes by itself, and a loop needs only the claim about `now.io.now` as its invariant.
- **`std::net` has no such clauses,** nor has `Resolver`. `std::os::linux`, `io::send_message` and `Signals` do.
- **Keep locks and closures out of these functions.** Rattle makes no `-io` proof for the `unlock()` of a leveled mutex, nor for a closure. Let one function take what it needs from under the lock, and another do the IO.
- **Make a descriptor linear, with a `close(self)`.** A `Drop` that closes is a call that the claim has to allow everywhere.
- **See it fail:** move the first call behind the loop, and prove an unchanged copy beside it. A typo fails too, which looks the same.

### Foreign calls

**For a library that C calls,** declare each function in an `unsafe extern "Rattle"` block, give it a model in the program, and name C's in `[c]`: [the proof then needs no axiom](c_abi/README.md#a-library-that-c-calls). Types that such a function takes go beside its declaration, in a crate below the one that calls it, or nothing links. **Don't write what `snek ffi` can:** `rattle/snek.sh ffi CRATE --lang c` writes `CRATE_c`, all of a crate's C functions over [`ffi_runtime`](ffi_runtime), and `CRATE_raw` for its callbacks. If Git has a `CRATE_c`, run that again after each change of what `CRATE` exports or of its docs, then `just mir --upload CRATE_c`. A test compares them. A program that Rattle's own compiler makes gets its C as follows.

What `std` lacks can come from C or Rust, by an `unsafe extern` block. Each contract there is an axiom, and a verdict with one covers the MIR and not the executable. The `[foreign]` of [`native_ffi`'s `snek.toml`](native_ffi/snek.toml) names the code and the list of axioms, `just prove` does the rest, and the [README](native_ffi/README.md#foreign-calls) has what calls cost. For a new program, start with an empty list: the error has what belongs there.

- Use `#[unsafe(defines(path))]` to supply a Rattle body for a declaration. For a foreign dependency, check the premises of `IsVerifiedBeside` in `$R/logic/foreign/src/Verified.antt`.
- **Ask for as few clauses as you can.** A `&mut [T]` keeps its length by its type, and a `u8` needs no bound. Leave out what the caller can check, and say nothing of the foreign side's own state.
- **Test each axiom,** as [`native/tests/contracts`](../native/tests/contracts) does, and see a false one caught there. Rattle proves whatever it implies.
- Mark each `#[total]`, or its callers can't be. That is an axiom too, so nothing may block.
- A verdict refuses a callback, an export, a `dyn` and a clause about IO, and `extern "Rust"` takes no struct by value. Hide a `Box<dyn ..>` in an opaque type.

## Fast and provable: four patterns from Rattle's examples

**`chunks`: split, prove the halves, and join.** `split_at_mut` gives two disjoint `&mut` with no copy. State the claim over a chunk (`AllDone`), and prove once that a list's chunks are those of its halves. The same shape fits a buffer with a published front and a writable rest. Its threads don't translate, but the proof is the same with none.

**`zlib`: guess freely, and check in one place.**

- A search or a heuristic needs bounds and an end, and no `ensures`. Only a narrow sink, whose `requires` asks for validity, can emit. A bad guess then costs speed and never correctness.
- Check the slack once, run a fixed-width loop, and leave the rest to a simple tail in a function of its own:

```rattle
#[total]
pub fn mask(bytes: &mut [u8], word: u64) {
    let mut at = 0;
    'words: while bytes.len() - at >= 8 {
        let chunk: &mut [u8; 8] = chunk_at_mut(bytes, at);
        *chunk = (u64::from_le_bytes(*chunk) ^ word).to_le_bytes();
        at += 8;
    }
    let key = word.to_le_bytes();
    'tail: while at < bytes.len() {
        bytes[at] ^= key[at % 8];
        at += 1;
    }
}
```

```antt
abbrev pub mask {𝓁} : mask-given {𝓁, _}
mask = record {
  words = λ now. now.at ≤ length now.bytes.old;
  words-measure = λ now. length now.bytes - now.at;
  tail = λ now. now.at ≤ length now.bytes.old;
  tail-measure = λ now. length now.bytes - now.at;
}
```

- `auto` proves the rest of that. `>= 7` in place of `>= 8` leaves `chunk_at_mut`'s `requires` open.
- With no branch: always write, and move on by 0 or 1. `tokens[count] = x; count += more;` needs one spare slot and `more ≤ 1`.
- Copy the fields of a `&mut self` to locals before a hot loop, and write them back after it.
- Put wide loads and stores (`load64`, `store16`) in a small crate, each with one contract. Copy `$R/examples/zlib/bytes`.

**`ray_tracer`: claim a tolerance, and not bits.** `Near size error a x` says that the float `a` stands for the real `x`. Prove one lemma for each operation, and compose them. Wrap lanes in a `Copy` struct with a `Model` (`lanes/src/floats.rt`), and lay out data as arrays of structs of eight lanes. Use `Simd` and not `asm fn`, whose machine code is only for x86-64.

**`rounding`: keep rare cases out of line.** A rare fix-up goes in a `#[cold] #[inline(never)]` function, so that it stays a branch that is predicted and not a select that the result waits for. Our Rust has the same attributes, but `rustc` decides on its own, so look at what it made.

## Proofs that scale

- **Split crates at about 1,000 lines.** Every edit proves the whole crate again, and one of 3,000 generated functions takes over half of a step limit that can't be raised. Derives and closures count too.
- A declaration has 50,000,000 steps, and a tactic call 10,000,000 (`steps n` at its end raises that). Hitting one says nothing of the goal. Cut the answer into typed steps with `only (..)`.
- `abbrev pub` lets clauses and tactics see inside. Use `unfoldable pub` for a large definition, with `unfolding NAME` where it matters. A plain `pub` is shut outside its file.
- Label every loop. `'scan: while` names its fields `scan` and `scan-measure`, whatever its condition becomes.
- In a large `match`, write `=> return x`, so that the arms don't join.
- **Find the smallest useful ruleset.** `just lookup --rulesets` lists all imports and bodies. Give it a member name to find the sets that include it. For a helper that takes the facts of one goal, prefer `needs.f-at-GOAL` to the numbered type in a hole.
- If inference loses a fact at a callback, state `F-Fn.pre` and `F-Fn.post` explicitly. See [Contracts and higher-order code](../.agents/skills/rattle/references/features.md#contracts-and-higher-order-code) for pointer totality, starred calls and multiple triples.
- Put the mathematics in lemmas that cite no goal, and add those to the `default_tactic`.
- Declare a relation that has to hold over many calls as `unfoldable`, and put its reflexivity and transitivity lemmas in the `default_tactic`. Callers then need almost no proof by hand, as with `Drains` of [`kuic_sent`](kuic_sent/lemmas/Drains.antt).
- When a goal about a whole record fails, answer it field by field with `grind default_tactic`. An exact clause, such as `self.new ≡ record self.old { .. }`, lets `auto` prove large goals.

## What an edit costs

The figures below were measured before `kuic_varint` was split from `kuic_base`. They describe an edit to `kuic_base`, and the CPU time of `just prove kuic_wire kuic_recovery` after it. 16 crates were above it:

| Edit | Crates above that run again | CPU |
|---|---:|---:|
| The proof of a lemma or a goal | 0 | 7 to 16 s |
| A function's body | 0 | 24 s |
| A new clause, lemma in `lemmas/` or definition in `specs/` | 16 | 430 to 451 s |

- **Keep a lemma in `proofs/` until another crate needs it,** and then put it in the highest crate that all its users have below them. Add what a low crate exports in one go.
- `#![total(derives)]` stands in for `#[total]` on each type with a derive.

## Native builds

Seven of our ports ran their interpreter's cases in a loop, on a busy host. CPU time, as a geometric mean, against `mir2rs` and `rustc -O3`:

| `rustc -O3` | with `lto = "fat"` | and mimalloc | Rattle `-O3` | `--whole-program` | and `--profile` |
|---:|---:|---:|---:|---:|---:|
| 1.00 | 0.95 | 0.92 | **0.83** | 0.86 | **0.74** |

- For stack estimates on proved baseline builds or thread traces on instrumented copies, see [native tools and their limits](../.agents/skills/rattle/references/features.md#tools-in-the-pinned-source). Neither result is a proof.
- **A profile pays:** 10 to 11% less than `-O3` alone over two runs, and 24 to 33% on `moq_priority` and `kuic_recovery`. It was measured on the cases that trained it, so expect less. No theorem depends on a profile, so a stale one costs only speed. Making one takes Rattle's compiler with `$R/tools/profile/counting.patch`, half an hour of building, and we have no recipe for that yet.
- **`--whole-program` doesn't, on average:** 0 to 4% slower than `-O3` alone over three runs. `just prove --o3` passes it, so time both.
- `rattle build --unproved --incremental` takes 0.03 s of CPU for an edit, but a plain `-O3` build takes only 2.6 s.

## Tried, and not worth it here

| Feature | What we saw |
|---|---|
| `m-default_tactic` for one module | It works, but took as much CPU in 3 crates, and could replace 169 of 42,657 lines of proofs. A wide set isn't what makes a proof slow. |
| Fewer threads for a proof | As much CPU with 1 as with 4. |
| `grind` with a callee's clause that starts `(rest : List ℕ) →` | It finds no instance. Name it: `let one = known.varint.ensures.inverse x [] .. in`. |
| `grind` with a contract that quantifies over a bound | It fails. Pass the bound as an argument. |
| `--processor x86-64-v4` | It only picks the code of an `asm fn`, and we have none. |
| `Brand`, `#[may_dangle]`, `#[dyn_form]`, `#[tail_form]`, `ArcTail` | Not tried: no port has a place for one yet. |
| `tools/frames` | Not tried: it takes another patched compiler. |
| `Prim.Axiom.{lem,ac}` | No proof of ours needs them. A verdict lists each axiom, so keep to none. |

## Pitfalls

| You write | What happens |
|---|---|
| `Some LIMIT ↦ ⊤` in a clause | `LIMIT` is a fresh variable that matches anything. Write `result ≡ Some types.LIMIT`. |
| `a - b` on `ℕ` | It stops at 0, so state `b ≤ a` as well. |
| `a+b`, `[1, 2]` in AnTT | `a+b` is one name. Write `a + b` and `[ 1, 2 ]`. |
| `Box<dyn Trait>` in a crate with `#![never_panics]` | A call or drop through it may panic, unless the trait's method has a `spec` with `panics_only_if (Lift ⊥)`. No impl of that may be in such a crate, so put the trait in a crate below and the impl in one above, as [`ffi_parked`](ffi_parked/src/lib.rt) and [`ffi_free`](ffi_free/src/lib.rt) do. Such a type isn't `Hidden` any more, and its `impl Model` needs `ghost reads_ends = { true };`. |
| `#[never_panics]` on a generic function | It assumes that every method of its bounds never panics, and each caller owes that. If it calls none, write `panics_only_if { ⊥ }`. |
| `xs.iter().map(\|x\| v.push(*x))` | A captured `&mut` is lost to the proof. Use a `for` loop. |
| An index loop where `for x in xs` would do | `now.x-iterator` is the list that is left, which `auto` handles by itself. |
| `antt` by hand, with an old cache | AnTT has accepted false statements from a stale cache. `just prove` starts each step without one, and only `just check`, which proves nothing, keeps one. Don't go around them. |
| `Relaxed` | It acts as an acquire or a release, so it can cost more on ARM64. |
| A mistake that you plant in `rattle/` | `just mir` leaves its hashes in `mir/`. Run it again once the mistake is gone. |
| `==` on your own type, in the dialect | A proof learns nothing of its result. Use `cmp` or `matches!`. |
| A `Model` for a generic struct | It needs the bounds on the struct itself, and `#[keyed_by(..)]` if the struct holds a keyed type. |
| `data` or `open` as a name in AnTT | Both are reserved. |
| An overloaded constructor in a clause | A clause can't name it. |
| A pattern variable with the name that is being declared | It is refused, so take another name. |
| A type that `mir2rs` exports with a ghost invariant below it | It is opaque in Rust. Give the exported struct plain fields, and keep its functions in one `impl`. |
| A linear type in an export of `mir2rs` | It is refused. Export a function that replays encoded steps. |
