#[unsafe(no_mangle)]
pub extern "C" fn fixture_add(value: u32) -> u32 {
    value.wrapping_add(offset::OFFSET)
}

#[unsafe(no_mangle)]
pub extern "C" fn fixture_double(value: u32) -> u32 {
    value.wrapping_mul(2)
}
