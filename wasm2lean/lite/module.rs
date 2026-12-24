//! The exports of `lite.wasm`, on raw memory. `Proof.lean` is about the module that this compiles to.

/// Reads the header of a group in this version, and gives 1 with its numbers at `out`, or 0 if there is none.
///
/// # Safety
///
/// The bytes and the place for the numbers have to be there.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn group(
    version: u32,
    at: *const u8,
    count: usize,
    out: *mut [u64; 4],
) -> u32 {
    // SAFETY: the caller has put this many bytes there.
    let bytes = unsafe { std::slice::from_raw_parts(at, count) };
    let Some(it) = leaf::group(u8::try_from(version).unwrap_or(0), bytes) else {
        return 0;
    };
    // SAFETY: the caller has room for them there.
    unsafe { out.write_unaligned([it.subscribe, it.key, it.frame_start, it.read as u64]) };
    1
}

/// The same for a datagram.
///
/// # Safety
///
/// The bytes and the place for the numbers have to be there.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn datagram(
    version: u32,
    at: *const u8,
    count: usize,
    out: *mut [u64; 5],
) -> u32 {
    // SAFETY: the caller has put this many bytes there.
    let bytes = unsafe { std::slice::from_raw_parts(at, count) };
    let Some(it) = leaf::datagram(u8::try_from(version).unwrap_or(0), bytes) else {
        return 0;
    };
    let numbers = [
        it.subscribe,
        it.has_sequence as u64,
        it.sequence,
        it.timestamp,
        it.read as u64,
    ];
    // SAFETY: the caller has room for them there.
    unsafe { out.write_unaligned(numbers) };
    1
}
