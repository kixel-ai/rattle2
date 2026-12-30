# Views for the translators

<!-- proven -->
| Claim | How we know |
|---|---|
| `views`, which only exists to test how `mir2rs` lends values, never panics, and each call ends | **Proven** by Rattle, about its MIR |
<!-- /proven -->

It keeps values whose fields Rust lays out just as Rattle does, and others that it doesn't. That Rust reads the right ones through [their views](../../docs/mir2rs.md#borrowed-views) is only **tested**, by [the same operations](../../generated/views/tests/views.rs) from safe Rust and in Rattle's interpreter on [its inputs](mir/cases.txt).
