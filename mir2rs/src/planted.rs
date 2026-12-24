//! The mistakes that `mir2rs/tests/planted.py` has the translator make, one at a time, to see that our tests notice.
//! `MIR2RS_PLANTED` names it, and only a build with the feature `planted` reads that or has any mistake to make. No crate
//! turns the feature on.

/// The first of these, or in a build with mistakes the one that `MIR2RS_PLANTED` names.
#[cfg(not(feature = "planted"))]
macro_rules! plant {
    ($right:expr $(, $name:literal => $wrong:expr)+ $(,)?) => {
        $right
    };
}
#[cfg(feature = "planted")]
macro_rules! plant {
    ($right:expr $(, $name:literal => $wrong:expr)+ $(,)?) => {
        match $crate::planted::picked() {
            $(Some($name) => $wrong,)+
            _ => $right,
        }
    };
}
#[cfg(feature = "planted")]
pub const VARIABLE: &str = "MIR2RS_PLANTED";

#[cfg(feature = "planted")]
pub fn picked() -> Option<&'static str> {
    static PICKED: std::sync::LazyLock<Option<String>> =
        std::sync::LazyLock::new(|| std::env::var(VARIABLE).ok());
    PICKED.as_deref()
}

/// Mistakes in the runtime: the file, what is there once, and what takes its place.
#[cfg(feature = "planted")]
const RUNTIME: [(&str, &str, &str, &str); 6] = [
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
