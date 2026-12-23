//! What `mir2rs` translates, with exports that JavaScript can call on raw memory. `run.py` compares them with `mir2wasm`'s.

/// The four functions of `varint`, each on some bytes.
#[cfg(feature = "varint")]
macro_rules! export {
    ($($name:ident)*) => {$(
        /// # Safety
        ///
        /// The bytes have to be there.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(at: *const u8, count: usize) -> u64 {
            // SAFETY: the caller has put this many bytes there.
            varint::$name(unsafe { std::slice::from_raw_parts(at, count) })
        }
    )*};
}
#[cfg(feature = "varint")]
export!(value rest size written);

/// Filters `at + n` samples in place, as `comb_run` of `run.mjs` has `mir2wasm`'s module do.
///
/// # Safety
///
/// The samples have to be there, and 120 weights.
#[cfg(feature = "comb")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run(samples: *mut f32, weights: *const f32, at: usize, n: usize) -> u32 {
    use comb::{Tapset, Window, comb, fade, filter, filter_in_place};

    // SAFETY: the caller has put these there, and they don't overlap.
    let (samples, weights) = unsafe {
        (
            std::slice::from_raw_parts_mut(samples, at + n),
            std::slice::from_raw_parts(weights, 120),
        )
    };
    let (Ok(old), Ok(new), Ok(window)) = (
        Tapset::try_from(0),
        Tapset::try_from(1),
        Window::try_from(weights),
    ) else {
        return 0;
    };
    let old = filter(100, 0.5, old);
    let new = filter(150, 0.25, new);
    let Some(comb) = comb(fade(old, new, Some(window)), at, n) else {
        return 0;
    };
    filter_in_place(samples, comb).is_ok().into()
}
