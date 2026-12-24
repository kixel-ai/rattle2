//! What a translation says as text, for the tests of several crates to compare with what the original says.

/// FNV-1a.
pub fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
    })
}

/// With the fields of each struct sorted by name, as a derived `Debug` prints ours in the order that Rattle lays them out in.
/// Miri takes most of a test's time for this, so it looks at bytes, and copies all between two fields at once.
pub fn sorted(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    // Where the fields start in `out`, for each open bracket. Only a struct's has any.
    let mut open: Vec<Vec<usize>> = Vec::new();
    // What is before this is in `out`.
    let mut done = 0;
    let mut at = 0;
    while at < bytes.len() {
        let it = bytes[at];
        at += 1;
        match it {
            b'[' | b'(' => open.push(Vec::new()),
            b']' | b')' => assert!(
                open.pop().is_some_and(|it| it.is_empty()),
                "another bracket is open"
            ),
            b'{' => {
                out.push_str(&text[done..at]);
                open.push(vec![out.len()]);
                done = skip_spaces(bytes, at);
            }
            b',' if open.last().is_some_and(|it| !it.is_empty()) => {
                out.push_str(text[done..at - 1].trim_end_matches(' '));
                out.push_str(", ");
                open.last_mut().expect("a struct").push(out.len());
                done = skip_spaces(bytes, at);
            }
            b'}' => {
                out.push_str(text[done..at - 1].trim_end_matches(' '));
                let starts = open.pop().expect("an open bracket");
                let first = *starts.first().expect("a struct is open");
                let ends = starts[1..]
                    .iter()
                    .map(|next| next - ", ".len())
                    .chain([out.len()]);
                let mut fields: Vec<_> = starts
                    .iter()
                    .zip(ends)
                    .map(|(at, end)| &out[*at..end])
                    .collect();
                fields.sort_unstable();
                let fields = fields.join(", ");
                out.truncate(first);
                out.push_str(&fields);
                out.push('}');
                done = at;
            }
            _ => {}
        }
    }
    assert!(open.is_empty(), "a bracket is open");
    out.push_str(&text[done..]);
    out
}

/// Where the spaces that start here end.
fn skip_spaces(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at) == Some(&b' ') {
        at += 1;
    }
    at
}
