//! The exports of `auth.wasm`. `Proof.lean` is about the module that this compiles to.

/// Which of two grants a role asks for.
#[unsafe(no_mangle)]
pub extern "C" fn asked(subscribes: u32, publish: u64, subscribe: u64) -> u64 {
    leaf::asked(subscribes != 0, publish, subscribe)
}

/// Whether a prefix ends at a segment of the path that starts with its bytes. If the path goes on, the lowest 8 bits of
/// `next` are its next byte.
#[unsafe(no_mangle)]
pub extern "C" fn ends(more: u32, next: u32, escaped: u32) -> u32 {
    leaf::ends(more != 0, next as u8, escaped != 0) as u32
}

/// What a lease has to do at `now`: 0 for nothing, 1 to ask again and 2 to end.
#[unsafe(no_mangle)]
pub extern "C" fn due(
    asks: u32,
    next: u64,
    ends: u32,
    expires: u64,
    now: u64,
    requested: u32,
) -> u32 {
    leaf::due(
        asks != 0,
        next,
        ends.min(2) as u8,
        expires,
        now,
        requested != 0,
    ) as u32
}
