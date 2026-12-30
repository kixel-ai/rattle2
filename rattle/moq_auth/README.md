# Authorization

<!-- proven -->
| Claim | How we know |
|---|---|
| What [`moq_auth`](#authorization) lets a token do at a path, the scope of its key allows too, in the same role | **Proven** by Rattle, about its MIR, [in detail](#authorization) |
| `moq_auth` decides the same as moq's own | **Tested**, [in detail](#authorization) |
<!-- /proven -->

What moq's [`moq-auth`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987/rs/moq-auth) decides, in [`moq_auth`](.): what a token, a key's scope and an auth server's grant allow, and when a lease is due or over. It stands on [`kixel_net`](../kixel_net)'s prefixes, which the wire codecs use too.

A path below is its list of segments, so `foo` doesn't cover `foobar`, and `a\/b` is one segment. A set grants a path if one of its prefixes starts it. Each of these is a contract of the function that runs:

| | **Proven** by Rattle, about the MIR |
|---|---|
| 1 | `Prefix::matches` and `overlaps` compare by segments |
| 2 | `Prefixes::covers` is true exactly if all that the other set grants, this one does |
| 3 | `rooted` grants beneath the root what the set grants, and nothing outside the root |
| 4 | `rebase` grants a path exactly if the set grants the root and that path |
| 5 | Making a set, `insert` and `intersect` lose nothing and add nothing |
| 6 | What `Claims::authorize` grants at a path is exactly what the token grants beneath it, for each role |
| 7 | If `Scope::allows` a token, the scope grants all that the token does, in the same role, so [`Scope::authorize`](src/claims.rt) never gives more than the scope |
| Leases | The deadline is as long after now as the expiry is after the wall clock. Once it has come, `due` says so, even if a re-check is due too. A re-check or a failure doesn't move it. What ended a lease first stays, and no grant changes it then. A valid grant hasn't expired, and has an expiry if it asks for re-checks |
| Limits | A valid grant has at most 1,024 prefixes in each of its lists |
| The wire | A pattern reads as the prefix that it spells. `link` with a false `peer` is an error. An expiry in seconds is never late, and a not-before time never early |

Every function ends, and none panics or overflows.

[`decide.rt`](src/decide.rt) has all that Rust and [other languages](../../docs/rust2.md#what-is-proven-and-what-is-tested) can call. It takes and gives texts, numbers and lists, and a refusal is a code and a message. Rows 6 and 7 are **proven** of its functions too, for a scope and claims whose prefixes may be malformed.

**Not proven:** that `authorize`, `rooted` and `allows` refuse only what they must, what an error says, which roots, tiers, details and metadata are valid, and what `Prefixes::overlaps` answers. These are only tested.

**It does the same as moq's own crate**, by [`just parity moq_auth`](../../parity/auth/src): on every text of up to 7 of the characters `a`, `.`, `/`, `\` and `*`, every root, prefix and path of up to 3 of `a`, `b`, `/` and `\`, every scope and token of up to 2 of `a`, `/` and `\`, all pairs of 191 small sets, the tree and corpus of moq's own tests, and 4 million random inputs of each of five kinds. [Some of them](mir/cases.txt) are recorded, where Rattle's interpreter and our Rust give the same answers in debug, release, AddressSanitizer, wasm32 and armv7. Miri takes [a part](../../docs/testing.md#which-cases-miri-runs), and finds no undefined behavior or leak.

What stays in Rust, and is trusted: signatures and the check of a token's times, serde, which refuses a field that it doesn't know, HTTP, wakers, and reading the clocks. Read the monotonic clock before the wall clock, and pass that one pair to the lease: in the other order, a pause between them makes a grant longer. No proof covers that order.

What differs from moq's code: a caller passes in the time and the jitter. The jitter is in thousandths, so a delay may be a nanosecond longer. An expiry past the clock's range is `OutOfRange` and not `None`, though a lease never ends by it either. `Scope::authorize` is new. A whole grant is written by Rust, so moq's error for one that is too long to write isn't here.

As in moq, `authorize` doesn't check the token's root. A malformed one, such as `demo/*`, is read literally at or beneath it.
