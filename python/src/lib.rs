//! Safe functions over the C that `mir2c` wrote from proven MIR. rust2 exports them to Python.

/// Rattle's `&[u8]`, as the C has it.
#[repr(C)]
struct Slice {
    start: *const u8,
    len: usize,
}

unsafe extern "C" {
    fn spike_sum(bytes: Slice) -> u64;
}

/// Adds up the bytes.
pub fn sum(bytes: &[u8]) -> u64 {
    // Rattle proved `sum` for bytes whose total fits in a `u64`, which any this short have.
    assert!(
        bytes.len() as u64 <= u64::MAX / u64::from(u8::MAX),
        "too many bytes to add up"
    );
    // SAFETY: the slice is readable for the whole call, the C doesn't write to it, and the total fits.
    unsafe {
        spike_sum(Slice {
            start: bytes.as_ptr(),
            len: bytes.len(),
        })
    }
}
