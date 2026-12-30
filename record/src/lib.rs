//! Replays what Rattle's interpreter recorded of a crate: the calls in its `mir/calls.txt`, by the same script that the
//! interpreter ran, and the cases in its `mir/cases.txt`.

#[path = "../../rattle/record/src/calls.rt"]
#[rustfmt::skip]
mod calls;
mod cases;
#[cfg(test)]
mod test;

pub use calls::{Log, Show};
pub use cases::{Case, cases, every, has_only, replay};
pub use marks::partial;
use std::sync::{Mutex, PoisonError};

/// Panics on the first call that isn't as it was recorded.
#[track_caller]
pub fn assert_same(calls: &str, recorded: &str) {
    for (call, expected) in calls.lines().zip(recorded.lines()) {
        assert_eq!(call, expected);
    }
    assert_eq!(calls.lines().count(), recorded.lines().count());
}

/// Ordinary Cargo tests exercise the default dispatch without enabling the override.
#[macro_export]
macro_rules! each_set {
    ($library:ident, $test:expr) => {{
        #[cfg(mir2rs_test_sets)]
        $crate::each_set($library::test_avx2, $test);
        #[cfg(not(mir2rs_test_sets))]
        ($test)();
    }};
}

/// Runs the test with each set of vector registers that the build has and this CPU can run, by the crate's own `allow_avx2`.
/// Its tests share that, so only one at a time does this.
#[track_caller]
pub fn each_set(allow_avx2: fn(bool) -> bool, test: impl Fn()) {
    static ONE: Mutex<()> = Mutex::new(());
    // Another test that failed leaves nothing half done, as each sets it again.
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let has_avx2 = allow_avx2(true);
    test();
    if has_avx2 {
        assert!(!allow_avx2(false), "it can't pick the build's own set");
        test();
        allow_avx2(true);
    }
    // Last, so that a CPU which lacks something first shows what comes of that.
    assert_eq!(has_avx2, expects_avx2(), "it picks another set");
}

/// Whether a build has two sets, and this CPU has AVX2 and FMA.
fn expects_avx2() -> bool {
    #[cfg(all(
        target_arch = "x86_64",
        not(all(target_feature = "avx2", target_feature = "fma")),
        not(mir2rs_scalar)
    ))]
    return std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
    #[cfg(not(all(
        target_arch = "x86_64",
        not(all(target_feature = "avx2", target_feature = "fma")),
        not(mir2rs_scalar)
    )))]
    return false;
}
