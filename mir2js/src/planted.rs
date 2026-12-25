//! The mistakes that `mir2js/tests/planted.py` plants in the runtime and in MIR. `plant!` has those in the translator.

use rattle_ir::pkg::{self, Package};
pub use rattle_ir::planted::picked;

/// Mistakes in the runtime: the file, what is there once, and what takes its place.
const RUNTIME: [(&str, &str, &str, &str); 14] = [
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
    (
        "js-null",
        "rs/memory.ts",
        "return block === NOWHERE && i === 0;",
        "return i === 0;",
    ),
    (
        "js-order-of-bytes",
        "rs/memory.ts",
        "return a[i + k] < b[j + k] ? -1 : 1;",
        "return a[i + k] > b[j + k] ? -1 : 1;",
    ),
    (
        "js-order-of-lanes",
        "rs/memory.ts",
        "& 1) << i;",
        "& 1) << (lanes.length - 1 - i);",
    ),
    ("js-taken-twice", "rs/values.ts", "from.length = 0;", ""),
    (
        "js-view-for-copy",
        "rs/values.ts",
        "=> new kind(viewTyped(kind, vec));",
        "=> viewTyped(kind, vec);",
    ),
    (
        "js-any-text",
        "rs/values.ts",
        "if (!text.isWellFormed())",
        "if (text.length < 0)",
    ),
    (
        "js-nan",
        "rs/values.ts",
        "if (array[i] !== array[i])",
        "if (i < 0)",
    ),
    (
        "js-any-bigint",
        "rs/wide.ts",
        "return fitsBig(value, bits, signed) ? one(box(value, bits, signed)) :",
        "return bits > 0 ? one(box(value, bits, signed)) :",
    ),
];

/// Mistakes in the MIR of a map: how the first line of the function goes on after `fn`, what is there once, and what takes its place.
const MIR: [(&str, &str, &str, &str); 4] = [
    // The children go to the new node one earlier than the keys do.
    (
        "js-split",
        r#""std::collections::btree_map::node::impl-Node-K-V::split"<"#,
        "(_15, _4, _16)",
        "(_15, _2, _16)",
    ),
    // An iterator takes each node's entries from their end.
    (
        "js-order",
        r#""std::collections::btree_map::ranges::impl-Entries-a-K-V::next"<"#,
        r#"runs::impl-Run-a-K-V::next"<"#,
        r#"runs::impl-Run-a-K-V::next_back"<"#,
    ),
    // A key that is there is taken for one that belongs before it, so another value gets the same one.
    (
        "js-shared-key",
        "std::collections::btree_map::search::narrow<",
        "_32 = construct t4.0(_3)",
        "_32 = construct t4.1(_3)",
    ),
    // A key goes before the one that it belongs after.
    (
        "js-place",
        "std::collections::btree_map::search::narrow<",
        "_34 = add.strict usize _3, 1:usize",
        "_34 = add.strict usize _3, 0:usize",
    ),
];

/// A package with a mistake in the text of its MIR.
pub fn package(json: &[u8]) -> Result<Package, String> {
    let mut package = Package::read(json)?;
    package.program = rattle_ir::parse::parse(&mir(&pkg::text(json, &[])?))?;
    Ok(package)
}

/// The MIR of a program, which only has these functions if it has a map.
#[expect(
    clippy::panic,
    reason = "a mistake that can't be made has to stop the test"
)]
fn mir(text: &str) -> String {
    for (name, path, right, wrong) in MIR {
        if picked() == Some(name)
            && let Some(start) = text.find(&format!("\nfn {path}"))
        {
            let own = &text[start..];
            let own = &own[..own.find("\n}\n").unwrap_or(own.len())];
            let count = own.matches(right).count();
            if count != 1 {
                panic!("{path} has {count} of `{right}`, so `{name}` can't be planted");
            }
            let rest = &text[start + own.len()..];
            return [&text[..start], &own.replace(right, wrong), rest].concat();
        }
    }
    text.to_string()
}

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
