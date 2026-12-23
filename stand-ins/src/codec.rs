//! `rattle/codec`, as Rust's own library does it.

/// Every byte counts, and so does its place.
pub fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(1, |sum: u32, &it| {
        sum.wrapping_mul(16777619) ^ u32::from(it)
    })
}

/// Changes each byte by those of the key in turn.
pub fn mask(key: [u8; 4], bytes: &mut [u8]) {
    for (it, key) in bytes.iter_mut().zip(key.iter().cycle()) {
        *it ^= key;
    }
}

/// Writes two digits for each byte, and gives how many. If they don't fit it writes nothing, and gives how many do.
pub fn write_hex(bytes: &[u8], out: &mut [u8]) -> Result<usize, usize> {
    let digits: String = bytes.iter().map(|it| format!("{it:02x}")).collect();
    let room = out.len() / 2;
    let place = out.get_mut(..digits.len()).ok_or(room)?;
    place.copy_from_slice(digits.as_bytes());
    Ok(digits.len())
}

/// Where the byte is first.
pub fn find(bytes: &[u8], byte: u8) -> Option<usize> {
    bytes.iter().position(|&it| it == byte)
}

/// Takes the zeros off the end, and says if there were any.
pub fn trimmed(mut bytes: Vec<u8>) -> (Vec<u8>, bool) {
    let len = bytes.iter().rposition(|&it| it != 0).map_or(0, |it| it + 1);
    let is_shorter = len < bytes.len();
    bytes.truncate(len);
    (bytes, is_shorter)
}
