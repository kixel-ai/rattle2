# rattle2

Experiments that compile [Rattle](https://github.com/anthropics/rattle)'s MIR to other languages, starting with C.

Rattle proves a program, but only compiles it for x86-64 Linux. Its MIR is small and structured, so translating it to C could take a proven function to any platform, and through [rust2](https://github.com/kixel-ai/rust2) to any language.

**It works for one small function.** `sum` is proven in Rattle, translated to C, and called from Python:

```python
import rattle2_spike
rattle2_spike.sum(b"rattle")  # 652
```

This is an unofficial experiment, not affiliated with Anthropic. Plans are in [quest/](quest/README.md).

## What is proven, and what is only tested

| Step | How we know |
|---|---|
| [`sum`](rattle/spike/src/main.rt) returns the sum of its bytes if that is below 2^64, stays in bounds, never overflows and ends | **Proven** by Rattle, about its MIR. That trusts [what Rattle trusts](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md#what-is-trusted) |
| [`mirtext`](rattle/mirtext) prints that MIR, and [`mir2c`](mir2c) translates it to C | **Tested.** `sum` and `tally` give the same answers as Rattle's interpreter on [203 inputs](rattle/spike/mir/cases.txt), with the C under ASan and UBSan. [Eight planted mistakes](mir2c/tests/interpreter.rs) all fail that test |
| The [Rust function](python/src/lib.rs) keeps `sum`'s precondition, and rust2 exports it to Python | **Tested** on the same inputs. The C compiler, rustc, rust2 and Python are trusted |

| [`wait`](rattle/wait) wakes whoever waits for a change, exactly once, and nobody else | **Proven** by Rattle, [as below](#waiting) |

`tally` only exists to test the translator. Rattle proves that it is safe, but not what it returns.

The inputs are short, so no test sees a sum above 32 bits. Nothing compares the printed MIR of `width` and `route` with anything, since we don't translate them.

## From Rattle to C

<table>
<tr><th>Rattle</th><th>MIR</th><th>C</th></tr>
<tr valign="top"><td>

```rust
#[total]
pub fn sum(bytes: &[u8]) -> u64
    requires { specs.total bytes.now < 2 ^ 64 }
    ensures { result ≡ specs.total bytes.now }
{
    let mut total = 0;
    let mut i = 0;
    while i < bytes.len() {
        total += bytes[i] as u64;
        i += 1;
    }
    total
}
```

</td><td>

```
fn spike::sum(_0: t1) -> u64 {
    term t0 = u8
    term t1 = core::slice::RefSlice<t0>
    let _1: u64
    let _2: u64
    let _3: usize
    let _4: bool
    let _5: usize
    let _6: usize
    let _7: u64
    let _8: usize
    let _9: u8
    let _10: non_null
    let _12: usize
    let _16: non_null
    _2 = 0:u64
    _3 = 0:usize
    block {
        loop {
            _5 = _3
            _6 = call "core::slice::impl-RefSlice-a-T-3::len"<t0>(_0)
            _4 = lt usize _5, _6
            cond _4 {
                _8 = _3
                _12 = extract _0.0.1
                _10 = extract _0.0.0
                _12 = sub.strict usize _12, _8
                _12 = sub.strict usize _12, 1:usize
                _16 = address_of *(_10: u8).further(_8)
                _9 = load *(_16: u8)
                _7 = cast u8 -> u64 _9
                _2 = add.strict u64 _2, _7
                _3 = add.strict usize _3, 1:usize
            } else {
                exit 1
            }
        }
    }
    _1 = _2
    return _1
}
```

</td><td>

```c
uint64_t spike_sum(struct core_slice_RefSlice__u8 _0) {
    uint64_t _1 = 0;
    uint64_t _2 = 0;
    uint64_t _3 = 0;
    uint8_t _4 = 0;
    uint64_t _5 = 0;
    uint64_t _6 = 0;
    uint64_t _7 = 0;
    uint64_t _8 = 0;
    uint8_t _9 = 0;
    unsigned char *_10 = 0;
    uint64_t _12 = 0;
    unsigned char *_16 = 0;
    _2 = UINT64_C(0);
    _3 = UINT64_C(0);
    {
        for (;;) {
            _5 = _3;
            _6 = core_slice_impl_RefSlice_a_T_3_len__u8(_0);
            _4 = _5 < _6;
            if (_4) {
                _8 = _3;
                _12 = _0.f1;
                _10 = _0.f0;
                _12 = _12 - _8;
                _12 = _12 - UINT64_C(1);
                _16 = (unsigned char *)((uintptr_t)_10 + _8);
                memcpy(&_9, _16, 1);
                _7 = (uint64_t)_9;
                _2 = _2 + _7;
                _3 = _3 + UINT64_C(1);
            } else {
                goto end1;
            }
        }
    }
    end1:;
    _1 = _2;
    return _1;
}
```

</td></tr>
</table>

The proof is [one invariant and one measure](rattle/spike/proofs/Invariants.antt) for the loop, and [a set of lemmas](rattle/spike/proofs/Lib.antt) for Rattle's tactic. The MIR on this page leaves out variables that are listed and never used.

## A drop flag

`route` moves its packet on only one branch, so its MIR keeps a flag, `_7`, for whether there is still a packet to drop. [The full MIR](rattle/spike/mir/shown.mir) of all three functions is what Rattle's verdict covers.

```rust
pub fn route(packet: Packet, is_ours: bool, inbox: &mut Vec<Packet>) {
    if is_ours {
        inbox.push(packet);
    }
}
```

```
fn spike::route(_0: t0, _1: bool, _2: non_null) -> unit {
    term t0 = spike::Packet
    term t1 = alloc::alloc::Global
    term t2 = impl "alloc::alloc::impl-Allocator-for-Global"
    term t3 = alloc::vec::Vec<t0, t1, t2>
    term t4 = impl "spike::Packet::impl-Drop"
    let _3: non_null
    let _4: non_null
    let _5: unit
    let _6: t0
    let _7: bool
    let _8: non_null
    let _12: unit
    with_storage _3: t0 {
        _7 = 0:bool
        store *(_3: t0) = _0
        _7 = 1:bool
        cond _1 {
            _4 = address_of *(_2: t3)
            _6 = load *(_3: t0)
            _7 = 0:bool
            _5 = call "alloc::vec::impl-Vec-T-A::push"<t0, t1, t2>(_4, _6)
        }
        cond _7 {
            _8 = address_of *(_3: t0)
            _12 = call "spike::Packet::impl-Drop::drop"(_8)
        }
        _7 = 0:bool
        return 0:unit
    }
}
```

A getter such as `fn width(&self) -> u32` is one load:

```
fn "spike::impl-Rect::width"(_0: non_null) -> u32 {
    term t0 = spike::Rect
    let _1: u32
    _1 = load *(_0: t0).0.0
    return _1
}
```

## What the translator covers

- **Types**: unsigned integers up to 64 bits, `bool`, `()`, pointers, structs and arrays.
- **Values**: arithmetic, comparisons, casts, `load`, `store` and addresses of fields and elements.
- **Control flow**: `cond`, `switch`, `block`, `loop`, `exit`, `return`, stack storage and direct calls.

It refuses anything else and names it: enums, signed integers, floats, traits, allocation, threads and system calls. So it refuses `route`, whose `Vec` is generic over an allocator. The C is for 64-bit little-endian machines, since Rattle lays out types before it writes MIR, and it refuses to compile elsewhere. We have only run it on x86-64 Linux.

Three of its rules guard against C's own undefined behavior:

- Arithmetic is on `uint64_t` and then cut to its type, since C turns a `uint8_t` into a signed `int`.
- Every access is a `memcpy`, since MIR has no aliasing rules.
- An address is worked out as a number, since a C pointer may not leave its object.

## Waiting

[`rattle/wait`](rattle/wait) is a poll-based concurrency core in Rattle: a `Signal`, a `Channel`, a bounded `Queue`, `select!` and a task scheduler, for any number of threads. It isn't translated to Rust yet. A poll that can't finish returns what it waits for, and registering that is a separate step:

```rust
match queue.poll_pop(&mut tasks) {
    Poll::Ready(item) => use_it(item),
    Poll::Pending(wait) => match queue.register(task, wait) {
        Registered::Waiting => sleep(),
        Registered::AlreadyMet => poll_again(),
    },
}
```

| Claim | How we know |
|---|---|
| **No lost wake.** After a [change](rattle/wait/src/table.rt), whoever waited has a ticket, or still waits for what still isn't so. Registering turns away a wait that is met by now | **Proven** ([`sound_zero_lost`](rattle/wait/proofs/Theorems.antt)) |
| **No spurious wake.** Each ticket is for one waiter, whose key wasn't met before the change and is met by it. A wait that is registered before anything changed isn't turned away, unless 2^64 changes came before | **Proven** ([`precise_zero_spurious`](rattle/wait/proofs/Theorems.antt), and `unchanged` in [`table.rt`](rattle/wait/src/table.rt)) |
| **No ticket is dropped.** Every function delivers its own, in order, after it unlocks | **Proven.** Tickets are linear, so losing one doesn't compile |
| **Each ready task is queued once,** a task woken while it runs is run again, and a late wake can't reach a slot's next task | **Proven** of [what the scheduler's lock guards](rattle/wait/src/tasks.rt) |
| **No deadlock** between these locks, and no panic | **Proven** if callers take locks in order of level, as [`race`](rattle/wait/race/src/main.rt) does. Its two threads are proven to end |
| Two threads that sleep and wake through all of it finish | **Tested** by running `race`. It fails with two of the planted bugs below |
| [The part for Rust](rattle/wait/src/export.rt) calls its callback | **Tested.** It is proven safe, but nothing is known of the callback, so what calls it isn't proven to end |

The proofs use no axioms, and hold for a 32-bit and a 64-bit `usize`. Rattle refuses [five planted bugs](rattle/wait/bugs.py), each for its own reason: registering without looking again, looking for whom to wake too early, waking everyone, dropping a ticket, and dropping all of them.

They don't say that a woken task runs soon, or that a caller who gets `AlreadyMet` polls again.

## Was it painful?

Less than we expected. Proving `sum` and compiling our Rattle tools both worked on the first try, and MIR maps to C almost line by line. What it cost:

- **The toolchain.** Anthropic publishes no compiler, and building it took 2 hours and 10 minutes on 24 cores. We did that once. [Others got the same file](https://github.com/anthropics/rattle/issues/13), byte for byte, so `just toolchain` now downloads an unofficial copy in seconds and accepts only our build's hash. The first `just mir` still takes about 10 minutes and 10 GB of disk, since it proves the standard library itself. Later ones take a minute or two.
- **The sandbox.** This took the most fixing. Bazel expects an ordinary Linux, and our first build failed because another package's `sha256sum` hid the real one.
- **Generics.** Even `bytes.len()` is a call to a generic function, so the translator has to make an instance for each type.
- **Allocation.** `route` reaches 14 functions, and those need traits, enums and aborts. That is the next real piece of work.

## Development

```bash
nix develop --command just ci   # every check, without Rattle
just toolchain                  # download the pinned Rattle, and check its hash
just wait                       # prove rattle/wait, run it, and check that planted bugs are refused
just mir                        # prove rattle/spike again, and rewrite its MIR, answers and C
just bootstrap                  # build the pinned Rattle from source instead, which takes hours
```

Rattle is [pinned](rattle/pin.sh) to one commit, and only ever runs in [a sandbox](rattle/sandbox.sh) that can't see your home directory. It stays in `~/.cache/rattle2`.
