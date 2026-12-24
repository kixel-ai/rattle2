//! What a translation says as text, for the tests of several crates to compare with what the original says.

use std::fmt::Write;

/// FNV-1a.
pub fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
    })
}

/// With the fields of each struct sorted by name, as a derived `Debug` prints ours in the order that Rattle lays them out in.
pub fn sorted(text: &str) -> String {
    // What is before each open bracket, with that bracket, and what is in it.
    let mut open = Vec::new();
    let mut now = (' ', vec![String::new()]);
    for it in text.chars() {
        match it {
            '{' | '[' | '(' => open.push(std::mem::replace(&mut now, (it, vec![String::new()]))),
            '}' | ']' | ')' => {
                let (bracket, mut parts) =
                    std::mem::replace(&mut now, open.pop().expect("an open bracket"));
                parts = parts.iter().map(|it| it.trim().to_owned()).collect();
                if bracket == '{' {
                    parts.sort();
                }
                let last = now.1.last_mut().expect("a part");
                write!(last, "{bracket}{}{it}", parts.join(", ")).expect("room");
            }
            ',' => now.1.push(String::new()),
            it => now.1.last_mut().expect("a part").push(it),
        }
    }
    now.1.join(",")
}
