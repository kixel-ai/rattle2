use super::*;
use alloc::string::ToString;

#[test]
fn it_is_sha256_and_reads_what_it_writes() {
    let digest = Digest::of(b"abc");
    let text = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(digest.to_string(), text);
    assert_eq!(text.parse(), Ok(digest));
    for bad in [
        "",
        &text[1..],
        &text.to_uppercase(),
        &text.replace('a', "g"),
    ] {
        assert_eq!(bad.parse::<Digest>(), Err(NotADigest));
    }
}

#[test]
fn no_two_lists_have_the_same() {
    let lists: [&[&[u8]]; 5] = [&[], &[b""], &[b"ab"], &[b"a", b"b"], &[b"", b"ab"]];
    for (index, one) in lists.iter().enumerate() {
        for other in &lists[..index] {
            let of = |list: &[&'static [u8]]| Digest::of_parts(list.iter().copied());
            assert_ne!(of(one), of(other));
        }
    }
}
