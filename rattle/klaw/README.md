# Model checking in Rattle

<!-- proven -->
| Claim | How we know |
|---|---|
| [`klaw`](#model-checking-in-rattle) searches and replays traces without panics, arithmetic errors or out-of-bounds access, assuming the model, key and predicate methods never panic | **Proven** by Rattle for the library's 64-bit MIR, including memory safety |
| The checker finds the expected shortest witnesses and fair cycles in the test machines | **Tested** by the [safety](src/test.rt) and [liveness](src/liveness/test.rt) tests and the bounded [handoff](../native_klaw_handoff/README.md) and [lifecycle](../native_klaw_lifecycle/README.md) models |
<!-- /proven -->

Add `"klaw"` to a model's `deps` and implement [`Machine`](src/lib.rt) to enumerate events and step a deterministic machine. The [breadth-first search](src/search.rt) keeps the first state for each key. Cloning must preserve behavior, and states with the same key must agree on rules, properties and labelled successors. Implement [`Fair`](src/liveness.rt) to label transitions with weak or strong fairness. A liveness counterexample gives a path to a cycle and the cycle to replay.

Run `just prove --tests klaw` to exercise the checker, as `just ci` does. Search verdicts and agreement with the [Rust handoff transcript](../../generated/moq_relay/tests/handoff.txt) are tested only. An infinite graph can prevent termination, and allocation failure can abort.

The core came from [`kixel-ai/klaw` at `c426da04`](https://github.com/kixel-ai/klaw/tree/c426da04064d32f3ae99ec5b961a7c1635bfc2ab/rattle/klaw). We maintain it here independently of the Rust crate.
