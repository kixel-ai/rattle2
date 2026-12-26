//! Shared TypeScript scalar vocabulary used by every caller-facing generator.

/// Exact scalar brands and the common owned-handle protocol.
pub const PRELUDE: &str = r#"/** An integer that Rattle proved fits in JavaScript's exact range. */
export type U53 = number & { readonly __u53: unique symbol };
export type U64 = bigint & { readonly __u64: unique symbol };
export type I64 = bigint & { readonly __i64: unique symbol };
export type U128 = bigint & { readonly __u128: unique symbol };
export type I128 = bigint & { readonly __i128: unique symbol };
export interface Owned { [Symbol.dispose](): void }
export interface Uint8Region { readonly at: U53; readonly length: U53; readonly bytes: Uint8Array }
"#;

#[cfg(test)]
mod test {
    use super::PRELUDE;
    #[test]
    fn brands_are_stable() {
        assert!(PRELUDE.contains("U53") && PRELUDE.contains("U128"));
        assert!(PRELUDE.contains("Symbol.dispose"));
    }
}
