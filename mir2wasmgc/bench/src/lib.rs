//! What `mir2rs` translates of MoQ's cores, with exports that JavaScript can call on raw memory. `run.py` compares them with
//! `mir2wasmgc`'s. `rattle/mir2wasm/bench` has those of `varint` and `comb`.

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

#[cfg(feature = "moq_auth")]
export!(moq_auth: claims_cases text_cases grant_cases wire_cases lease_cases);

#[cfg(feature = "moq_wire")]
export!(
    moq_wire: lite_cases ietf_cases message_cases clock_cases ledger_cases paths_cases times_cases codes_cases objects_cases
    options_cases ranges_cases requests_cases adverts_cases sessions_cases announces_cases
);
