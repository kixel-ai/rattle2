//! The two exports of `varint.wasm`, on raw memory. `Proof.lean` is about the module that this compiles to.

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
export!(value rest);
