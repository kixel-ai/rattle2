//! The mistakes that `mir2js/tests/planted.py` plants in the runtime. `plant!` has those in the translator.

pub use rattle_ir::planted::picked;

/// Mistakes in the runtime: the file, what is there once, and what takes its place.
const RUNTIME: [(&str, &str, &str, &str); 6] = [
    (
        "js-carry",
        "rs/wide.ts",
        "const hi = hiOf(a) + sign * hiOf(b) + Math.floor(lo / 4294967296);",
        "const hi = hiOf(a) + sign * hiOf(b);",
    ),
    (
        "js-carry-128",
        "rs/wide.ts",
        "const w2 = x.w2 + sign * y.w2 + Math.floor(w1 / 4294967296);",
        "const w2 = x.w2 + sign * y.w2;",
    ),
    (
        "js-endian",
        "rs/memory.ts",
        "num(block, i) | (num(block, i + 1) << 8)",
        "num(block, i + 1) | (num(block, i) << 8)",
    ),
    (
        "js-store-word",
        "rs/memory.ts",
        "word(value, k >> 2)",
        "word(value, 0)",
    ),
    (
        "js-overlap",
        "rs/memory.ts",
        "if (to === from && j < i)",
        "if (to === from && j > i)",
    ),
    (
        "js-shared-array",
        "rs/memory.ts",
        "if (block instanceof Uint8Array) return",
        "if (start === 0) return block; else if (block instanceof Uint8Array) return",
    ),
];

/// The text of this file of the runtime.
#[expect(
    clippy::panic,
    reason = "a mistake that can't be made has to stop the test"
)]
pub fn runtime(file: &str, text: &str) -> String {
    for (name, of, right, wrong) in RUNTIME {
        if picked() == Some(name) && file == of {
            let count = text.matches(right).count();
            if count != 1 {
                panic!("{file} has {count} of `{right}`, so `{name}` can't be planted");
            }
            return text.replace(right, wrong);
        }
    }
    text.to_string()
}
