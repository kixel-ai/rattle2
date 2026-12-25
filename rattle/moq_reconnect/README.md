# Reconnecting

<!-- proven: moq_dialer -->
| Claim | How we know |
|---|---|
| [`moq_dialer`](#reconnecting), what moq decides about the connection to a peer, has one dial and at most two sessions at a time, waits between its walks over the addresses, and ends once, with nothing left behind | **Proven** by Rattle, about its MIR, [in detail](#reconnecting) |
| `moq_reconnect`, by which Rust calls it, does what its contracts say, and each call ends | **Proven** by Rattle, about its MIR |
| `moq_dialer` decides the same as moq's own policy | **Tested**, [in detail](#reconnecting), in moq's own tests and in every state of its model |
<!-- /proven -->

What [`moq-net`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect.rs) decides about the connection to one peer: which address to dial, how long to wait, where a GOAWAY leads, when to leave a fallback for the better transport, and when to give up. The policy does no I/O. Rust tells it what happens, and `next` gives one thing to do at a time. Times and random numbers are arguments. moq doesn't use it yet.

| Crate | Decides | Ports |
|---|---|---|
| [`moq_redial`](../moq_redial) | How long each wait is, which redirect is allowed, and when peers send us around in a loop | [`redirect.rs`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect/redirect.rs), and `Backoff` in [`reconnect.rs`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect.rs) |
| [`moq_dialer`](../moq_dialer) | All the rest, in one [`Policy`](../moq_dialer/src/policy.rt) with one owner | `Core` in [`reconnect.rs`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect.rs) |

[`moq_reconnect`](.) has [what safe Rust calls](src/export.rt), and runs scripts. The contract of `next` is [`Nexts`](../moq_dialer/specs/Rules.antt), and [`Step`](../moq_dialer/specs/Rules.antt) has a rule for each line:

| | |
|---|---|
| **No panic or overflow, and every call ends** (`#![total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **One dial at a time.** A new dial, probe or question for credentials comes only while none is in flight, with a number that no other has. Each ends once, by its answer or an `Abandon`, or with the policy. The numbers are linear, so code that forgets one doesn't compile | **Proven** |
| **At most two sessions**, the live one and the one before it, a dial for the next one included, and Rust gets each back exactly once. The live one stays unless it closed, was told to go, has to make way, or its peer didn't answer the credential in time | **Proven** |
| **The old session serves for long enough.** It ends when it closes, when its time is up, when the live one is told to go too, or with the policy. A time that its peer gave never changes. If we left by ourselves, its time runs only while another session is established. It is asked to close early only once that one has all that its peer announced and the old one carries nothing | **Proven** |
| **Each wait before a walk** over the addresses is from a quarter of the delay to all of it, or what is left of the window for giving up. The delay grows up to its cap. Only a session that was established and healthy, and closed no loop, resets it. The window starts again then, and after the wait for a peer that restarts or a young session that the caller replaced | **Proven** |
| **No busy loop.** Each `Wait` ends later than now. At one instant, each action but a wait [takes from the work that is left](../moq_dialer/specs/Work.antt), so only so many come unless Rust tells something new. This leaves out a first delay of 0, which turns the waits off, and the clock's last instant, after 584 years | **Proven** |
| **Nothing is left undone.** When the policy waits, no GOAWAY, close, answer or time that Rust told is left to act on, and the wait ends when the next one is due | **Proven** |
| **`Done` comes once**, with no session, dial or news left. It takes the policy with it, so nothing can be asked after it | **Proven** |
| **It gives up only for a reason:** the only session ended, the window has passed, there are no credentials, a redirect is refused, or no session was ever established and the caller didn't ask for retries | **Proven** |
| **It dials only an address that it was given**, or one that an allowed redirect named: no weaker scheme, and the limits on hosts, local addresses and pinned certificates. A redirect of the live session's peer that isn't allowed ends the policy | **Proven**, given what Rust says of each URL |
| **A loop is reported only if an endpoint really came twice** ([`loops_are_real`](../moq_redial/specs/Theorems.antt)) | **Proven** |
| **It decides the same as moq's own policy, and knows the same after each call**: every time, delay, error and address | **Tested** by `just parity moq_reconnect`, which runs the port [beside moq's policy](../../parity/reconnect/moq-net/lockstep.rs) on 100,000 random scripts, in the 94 tests that `moq-net` has for this, and in `moq-tokio`'s search of moq's model with [`klaw`](https://github.com/kixel-ai/klaw), whose 3.5 million states cover each order of answers, GOAWAYs, closes and times of one address. A planted mistake that the proof lets pass, a young session that doesn't sit out a restart, fails two of each |
| The Rust answers as Rattle's interpreter and as moq | **Tested** on [1,500 recorded scripts](moq.txt) and [2,703 inputs](mir/cases.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on some of them in Miri |

**This holds only if Rust does its part:** it calls `next` until that says `Wait`, and again by that time and after all that it tells. When a probe got through, it does so before it goes on with the handshake, so that the session it leaves has given up its credentials. It answers each dial, probe and question by its number, says each GOAWAY, close and change of idleness, closes what it is told to close, and calls `end` if it stops early.

**The proof doesn't say** which of two allowed things comes first, or that a choice is the best one. So the comparison came first, and it found two mistakes: credentials that came too late for their dial left the policy waiting forever, and the error of such a dial had the number of a later one. Rules forbid both now.

**It differs from moq's policy:**

- Each dial, probe and question has a number, and an answer to an old one changes nothing. moq takes any answer for the dial in flight, and its caller has to drop the old one.
- It says when to stop each probe or question, and when to close each session. In moq they end as the policy drops them, and its caller has to know when a probe does.
- When a probe gets through, `next` says to leave the live session. moq's `probed` does that itself, before it returns.
- If a session closes just as its probe gets through, the close always goes first. In moq that depends on which of its two watchers wakes first.
- Spans are 64-bit nanoseconds, and the jitter draws an integer.

**What stays in Rust:** URLs, DNS, TLS, the dials, tokens and [their queue](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect/dials.rs), and the text of errors. `Machine` also has `state`, `told`, `set_clock` and `forget`. They are only for the comparison and the search, and nothing is proven of what they give.
