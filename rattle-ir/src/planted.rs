//! The mistakes that `mir2rs/tests/planted.py` has a translator make, one at a time, to see that our tests notice.
//! `MIR2RS_PLANTED` names it, and only a build with the feature `planted` reads that or has any mistake to make. No crate
//! turns the feature on.

/// The first of these, or in a build with mistakes the one that `MIR2RS_PLANTED` names.
#[cfg(not(feature = "planted"))]
#[macro_export]
macro_rules! plant {
    ($right:expr $(, $name:literal => $wrong:expr)+ $(,)?) => {
        $right
    };
}
/// The first of these, or the one that `MIR2RS_PLANTED` names.
#[cfg(feature = "planted")]
#[macro_export]
macro_rules! plant {
    ($right:expr $(, $name:literal => $wrong:expr)+ $(,)?) => {
        match $crate::planted::picked() {
            $(Some($name) => $wrong,)+
            _ => $right,
        }
    };
}

/// Names the mistake to make.
#[cfg(feature = "planted")]
pub const VARIABLE: &str = "MIR2RS_PLANTED";

/// The name of the mistake to make, if there is one.
#[cfg(feature = "planted")]
pub fn picked() -> Option<&'static str> {
    static PICKED: std::sync::LazyLock<Option<String>> =
        std::sync::LazyLock::new(|| std::env::var(VARIABLE).ok());
    PICKED.as_deref()
}
