//! A crate in `rattle/`, which `mir2rs` translates from MIR that Rattle proved. Only tests check the translation.

include!(concat!(env!("OUT_DIR"), "/lib.rs"));

// Only the repository's integration tests can opt into switching sets.
#[cfg(mir2rs_test_sets)]
#[doc(hidden)]
pub use simd::allow_avx2 as test_avx2;
