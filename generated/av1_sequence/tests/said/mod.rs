//! A hash of what a unit says, to compare with what `parity/av1` has `moq-mux` say.

use std::fmt::Debug;

/// FNV-1a of its text, with the fields of each struct sorted by name: a derived `Debug` prints them in the order that Rattle lays
/// them out in, and none of them holds a comma or a bracket of its own.
pub fn hash(it: &impl Debug) -> u64 {
    let text = format!("{it:?}");
    let mut open = Vec::new();
    let mut now = (' ', vec![String::new()]);
    for it in text.chars() {
        match it {
            '{' | '[' | '(' => open.push(std::mem::replace(&mut now, (it, vec![String::new()]))),
            '}' | ']' | ')' => {
                let outer = open.pop().expect("an open bracket");
                let (bracket, mut parts) = std::mem::replace(&mut now, outer);
                parts = parts.iter().map(|it| it.trim().to_owned()).collect();
                if bracket == '{' {
                    parts.sort();
                }
                let last = now.1.last_mut().expect("a part");
                last.push_str(&format!("{bracket}{}{it}", parts.join(", ")));
            }
            ',' => now.1.push(String::new()),
            it => now.1.last_mut().expect("a part").push(it),
        }
    }
    let text = now.1.join(",");
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(it)).wrapping_mul(0x100_0000_01b3)
    })
}
