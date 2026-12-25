# Varints for the translators

<!-- proven -->
| Claim | How we know |
|---|---|
| [`varint`](src/main.rt), which only exists to try the translators on, does what its contracts say, and each call ends | **Proven** by Rattle, about its MIR |
<!-- /proven -->

The varints of [`moq_coding`](../moq_coding), over an array and not a `Vec`. [`mir2wasm`](../mir2wasm/README.md#straight-to-webassembly) is compared with it, and nothing ships it.
