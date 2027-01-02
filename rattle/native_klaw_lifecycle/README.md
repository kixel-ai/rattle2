# Native `klaw` lifecycle model

<!-- proven: lockdown -->
| Claim | How we know |
|---|---|
| [`native_klaw_lifecycle`](#native-klaw-lifecycle-model), the relay shard, `lockdown` and the external [`klaw`](https://github.com/kixel-ai/klaw/tree/95821e8ade1e56f677495fe302590a7c8f5448a1/rattle/klaw) BFS and Tarjan searches are memory-safe and free of panics | **Proven** by Rattle for their 64-bit MIR |
| Lockdown refusal ends the model without serving either peer. After success, weak fairness leads to both peers closing. Without socket fairness the timer can starve them | **Tested** by the native executable over 896 bounded states |
<!-- /proven -->

The executable calls [`lockdown::lock_down`](../lockdown/src/lib.rt) on its own Linux thread before running the search. These system calls require native Rattle and Linux 6.12 or later with Landlock support. The shard alone also translates to Rust.

The search models both results of that call in [the worker loop](../native_relay/src/relay.rt). A refusal is terminal. After success, two peers compete for one datagram address. Each may open once, send the length and body of a port record separately, and disconnect at any point. The model replays each socket history on a fresh `Shard` because the shard cannot be cloned. Distinct histories count as separate states even if they end with the same owners. Timer events toggle one bit and never extend the history.

The search requires witnesses for refusal, closing the second peer on a duplicate port, and reusing a slot after EOF. Keeping only lockdown and timer events weakly fair gives the counterexample `[Lock(true)]` followed by `[Timer, Timer]` forever. These bounded results test the model and executable. They do not establish fairness of Linux scheduling or exercise real sockets.
