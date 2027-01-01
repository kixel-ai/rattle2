use std::sync::atomic::AtomicU64;

/// # Safety
/// Nonempty bounds delimit one aligned LLVM counter section valid for 'a.
/// All concurrent accesses must be atomic and the same width.
pub(crate) unsafe fn range<'a>(start: *const u64, end: *const u64) -> &'a [AtomicU64] {
    if start == end || start.is_null() {
        return &[];
    }
    // SAFETY: these bounds come from the same nonempty section, in order.
    let len = unsafe { end.offset_from_unsigned(start) };
    // SAFETY: the section is aligned for atomic u64s and lives for 'a.
    unsafe { std::slice::from_raw_parts(start.cast(), len) }
}
