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

/// The filter that `combRun` of `run.mjs` has `mir2wasm`'s module make.
///
/// # Safety
///
/// 120 weights have to be there.
#[cfg(feature = "comb")]
unsafe fn made<'a>(weights: *const f32, at: usize, n: usize) -> Option<comb::Comb<'a>> {
    use comb::{Tapset, Window, comb, fade, filter};

    // SAFETY: the caller has put them there.
    let weights = unsafe { std::slice::from_raw_parts(weights, 120) };
    let old = filter(100, 0.5, Tapset::try_from(0).ok()?);
    let new = filter(150, 0.25, Tapset::try_from(1).ok()?);
    comb(fade(old, new, Some(Window::try_from(weights).ok()?)), at, n)
}

/// Filters `at + n` samples in place.
///
/// # Safety
///
/// The samples have to be there, and 120 weights, which don't overlap.
#[cfg(feature = "comb")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run(samples: *mut f32, weights: *const f32, at: usize, n: usize) -> u32 {
    // SAFETY: the caller has put these there, and they don't overlap.
    let (comb, samples) = unsafe {
        (
            made(weights, at, n),
            std::slice::from_raw_parts_mut(samples, at + n),
        )
    };
    comb.is_some_and(|it| comb::filter_in_place(samples, it).is_ok())
        .into()
}

/// The same to other memory. Nothing calls this: it is here since `mir2wasm`'s module has it too, for their sizes.
///
/// # Safety
///
/// As for `run`, with room for `n` samples at `out`.
#[cfg(feature = "comb")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_into(
    samples: *const f32,
    weights: *const f32,
    at: usize,
    n: usize,
    out: *mut f32,
) -> u32 {
    // SAFETY: the caller has put these there, and they don't overlap.
    let (comb, samples, out) = unsafe {
        (
            made(weights, at, n),
            std::slice::from_raw_parts(samples, at + n),
            std::slice::from_raw_parts_mut(out, n),
        )
    };
    comb.is_some_and(|it| comb::filter_into(samples, it, out).is_ok())
        .into()
}
