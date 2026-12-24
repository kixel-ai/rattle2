//! The mistakes that `mir2rs/tests/planted.py` plants in the runtime. `plant!` has those in the translator.

#[cfg(feature = "planted")]
pub use rattle_ir::planted::{VARIABLE, picked};

/// Mistakes in the runtime: the file, what is there once, and what takes its place.
#[cfg(feature = "planted")]
const RUNTIME: [(&str, &str, &str, &str); 7] = [
    (
        "subtraction",
        "rt.rs",
        "self.unchecked_sub(other)",
        "other.unchecked_sub(self)",
    ),
    (
        "leak",
        "rt.rs",
        "std::alloc::dealloc(block, layout)",
        "let _ = (block, layout);",
    ),
    (
        "dirty-zeros",
        "rt.rs",
        "std::alloc::alloc_zeroed(layout)",
        "std::alloc::alloc(layout)",
    ),
    (
        "vec-twice",
        "rt.rs",
        "core::mem::ManuallyDrop::new(items)",
        "items",
    ),
    (
        "bitmask",
        "simd.rs",
        "<< (at / size_of::<T>())",
        "<< (at / size_of::<T>() / 2)",
    ),
    (
        "lane-fold",
        "simd.rs",
        "bytes[(i + FROM) % 16]",
        "bytes[(i + FROM + 1) % 16]",
    ),
    (
        "lane-width",
        "simd.rs",
        "within = within % 8 * 2",
        "within = 0",
    ),
    (
        "set-choice",
        "simd.rs",
        r#" && std::is_x86_feature_detected!("fma")"#,
        "",
    ),
];

/// The text of this file of the runtime.
#[cfg(not(feature = "planted"))]
pub fn runtime(_file: &str, text: &str) -> String {
    text.to_string()
}
#[cfg(feature = "planted")]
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
