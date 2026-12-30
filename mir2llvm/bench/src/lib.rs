//! What `mir2rs` translates of MoQ's cores, with exports that JavaScript can call on raw memory. `run.py` compares them with
//! the web backend's.

macro_rules! export {
    ($crate_:ident: $($name:ident)*) => {$(
        /// # Safety
        ///
        /// The bytes have to be there.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(at: *const u8, count: usize) -> u64 {
            // SAFETY: the caller has put this many bytes there.
            $crate_::$name(unsafe { std::slice::from_raw_parts(at, count) })
        }
    )*};
}

#[cfg(feature = "varint")]
export!(varint: value rest size written);

#[cfg(feature = "moq_auth")]
export!(moq_auth: claims_cases text_cases grant_cases wire_cases lease_cases);

#[cfg(feature = "moq_wire")]
export!(
    moq_wire: lite_cases ietf_cases message_cases clock_cases ledger_cases paths_cases times_cases codes_cases objects_cases
    options_cases ranges_cases requests_cases adverts_cases sessions_cases announces_cases
);

#[cfg(feature = "moq_route")]
export!(moq_route: mesh_cases hub_cases drain_cases tree_cases moved_cases);
#[cfg(feature = "moq_mux_core")]
export!(moq_mux_core: annexb_cases av1_cases fmp4_cases times_cases);
#[cfg(feature = "slab")]
export!(slab: cache_cases store_cases);
#[cfg(feature = "moq_track")]
export!(moq_track: ahead_cases asked_cases datagram_cases heads_cases late_cases moves_cases engine_cases quiet_cases cache_cases wanted_cases);
#[cfg(feature = "qmux")]
export!(qmux: pair_cases wire_cases);
#[cfg(feature = "moq_json")]
export!(moq_json: frames_cases window_cases);
#[cfg(feature = "moq_msf")]
export!(moq_msf: inits_cases tracks_cases values_cases);

/// The filter that `fir` of `bench.mjs` has the web backend's module make.
///
/// # Safety
///
/// Five weights have to be there.
#[cfg(feature = "fir")]
unsafe fn made<'a>(weights: *const f32, n: usize) -> Option<fir::Fir<'a>> {
    // SAFETY: the caller has put them there.
    let weights = unsafe { std::slice::from_raw_parts(weights, 5) };
    Some(fir::fir(
        Some(fir::Weights::try_from(weights).ok()?),
        0.5,
        n,
    ))
}

/// Filters the first `n` of `n + 4` samples in place.
///
/// # Safety
///
/// The samples have to be there, and five weights, which don't overlap.
#[cfg(feature = "fir")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run(samples: *mut f32, weights: *const f32, n: usize) -> u32 {
    // SAFETY: the caller has put these there, and they don't overlap.
    let (fir, samples) = unsafe {
        (
            made(weights, n),
            std::slice::from_raw_parts_mut(samples, n + 4),
        )
    };
    fir.is_some_and(|it| fir::filter_in_place(samples, it).is_ok())
        .into()
}

/// The same to other memory. Nothing calls this: it is here since the web backend's module has it too, for their sizes.
///
/// # Safety
///
/// As for `run`, with room for `n` samples at `out`.
#[cfg(feature = "fir")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_into(
    samples: *const f32,
    weights: *const f32,
    n: usize,
    out: *mut f32,
) -> u32 {
    // SAFETY: the caller has put these there, and they don't overlap.
    let (fir, samples, out) = unsafe {
        (
            made(weights, n),
            std::slice::from_raw_parts(samples, n + 4),
            std::slice::from_raw_parts_mut(out, n),
        )
    };
    fir.is_some_and(|it| fir::filter_into(samples, it, out).is_ok())
        .into()
}
