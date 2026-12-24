//! Compares the translation with the answers of moq-auth, which `just record moq_auth` wrote. The inputs are short paths and
//! prefixes, moq-auth's corpus and its tests of delegation, and random ones.

const RECORDED: &str = include_str!("../../../rattle/moq_auth/moq.txt");

#[test]
fn the_real_crate_agrees() {
    for (index, line) in RECORDED.lines().enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 24 != 0 || line.len() > 150) {
            continue;
        }
        let parts: Vec<_> = line.split(' ').collect();
        let [target, hex, answer] = parts[..] else {
            panic!("{line} hasn't three parts");
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let function = match target {
            "claims" => moq_auth::claims_cases,
            "text" => moq_auth::text_cases,
            "grant" => moq_auth::grant_cases,
            "wire" => moq_auth::wire_cases,
            "lease" => moq_auth::lease_cases,
            other => panic!("{other} is new"),
        };
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}

/// What the recorded hashes are of.
#[test]
fn answers_are_text() {
    let answer = moq_auth::claims(b"demo\na,\n\ndemo/a\nb,\n\ndemo");
    assert_eq!(answer.bytes(), b"allows yes\npublish [a/b]\nsubscribe\n");
    let answer = moq_auth::claims(b"\na,\n\n\n\na,\na");
    assert_eq!(answer.bytes(), b"allows no\npublish\nsubscribe []\n");
}
