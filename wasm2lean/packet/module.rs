//! The export of `packet.wasm`, on raw memory. `Proof.lean` is about the module that this compiles to.

/// Reads a header, and gives 1 with its numbers at `out`, or 0 if it is malformed.
///
/// # Safety
///
/// The bytes and the place for the numbers have to be there.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn header(
    at: *const u8,
    count: usize,
    grease: u32,
    out: *mut [u64; 11],
) -> u32 {
    // SAFETY: the caller has put this many bytes there.
    let Some(it) = leaf::header(
        unsafe { std::slice::from_raw_parts(at, count) },
        grease != 0,
    ) else {
        return 0;
    };
    let cids = [it.dst_at, it.dst_len, it.src_at, it.src_len];
    let numbers = [
        it.kind,
        it.bits,
        it.version,
        cids[0],
        cids[1],
        cids[2],
        cids[3],
        it.token_at,
        it.token_len,
        it.len,
        it.read,
    ];
    // SAFETY: the caller has room for them there.
    unsafe { out.write_unaligned(numbers) };
    1
}
