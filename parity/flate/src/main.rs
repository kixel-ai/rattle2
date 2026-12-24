mod frames;

/// Writes the tracks: for each its name, and its groups with their frames, each count and length as 4 bytes.
fn main() -> std::io::Result<()> {
    let mut out = Vec::new();
    let number = |out: &mut Vec<u8>, it: usize| out.extend((it as u32).to_le_bytes());
    for (name, groups) in frames::tracks() {
        number(&mut out, name.len());
        out.extend(name.as_bytes());
        number(&mut out, groups.len());
        for group in groups {
            number(&mut out, group.len());
            for frame in group {
                number(&mut out, frame.len());
                out.extend(frame);
            }
        }
    }
    std::fs::write(std::env::args().nth(1).expect("a path"), out)
}
