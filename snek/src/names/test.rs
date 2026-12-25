use super::*;

fn bodies(paths: &[&str]) -> Vec<u8> {
    let mut bytes = b"rattle bodies\n\x04".to_vec();
    for path in paths {
        // The hash before a name can end with any byte.
        bytes.extend([0x00, 0xd4]);
        if path.len() < 0x80 {
            bytes.push(u8::try_from(path.len()).unwrap());
        } else {
            bytes.push(u8::try_from(path.len() & 0x7f).unwrap() | 0x80);
            bytes.push(u8::try_from(path.len() >> 7).unwrap());
        }
        bytes.extend(path.bytes());
    }
    bytes
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|it| (*it).to_owned()).collect()
}

#[test]
fn only_functions_are_read() {
    let long = format!("a::{}::f", "m".repeat(200));
    let bytes = bodies(&[
        "a::b::impl-C-T::get",
        "a::b::impl-C-T::get::string-0",
        "a::b::impl-C-T",
        "a::b::C",
        "a::b::MOST::constant-value",
        "a::f::closure-1::Fn::call",
        "a::f",
        "other::g",
        &long,
    ]);
    let expected = format!("{}-f", "m".repeat(200));
    assert_eq!(
        functions(&bytes, "a"),
        set(&["b-impl-C-T-get", "f", &expected])
    );
    assert!(functions(&bytes[..20], "a").is_empty() && functions(b"a::", "a").is_empty());
}

#[test]
fn a_miss_names_what_was_meant() {
    let all = set(&[
        "coding-decode-impl-Decoder-a-bytes",
        "coding-varint-read_quic",
        "coding-varint-read_quic_all",
        "hop-new",
        "coding-varint-read",
        "main",
    ]);
    for (wanted, expected) in [
        (
            "read_quic",
            &["coding-varint-read_quic", "coding-varint-read_quic_all"][..],
        ),
        (
            "coding::decode::impl-Decoder",
            &["coding-decode-impl-Decoder-a-bytes"],
        ),
        ("decoder-a-bytes", &["coding-decode-impl-Decoder-a-bytes"]),
        ("coding-varint-read_quid", &["coding-varint-read_quic"]),
        ("a-hop-new", &["hop-new"]),
        ("hop-new-returns-clause", &["hop-new"]),
        ("entirely_else", &["coding", "hop", "main"]),
    ] {
        let found = near(&all, wanted);
        assert_eq!(found.prefixes, expected, "{wanted}");
        assert_eq!(found.is_close, wanted != "entirely_else");
    }
}

#[test]
fn many_are_cut() {
    let all: BTreeSet<_> = (0..20).map(|it| format!("m-f{it}")).collect();
    let found = near(&all, "m::f");
    // What all of them start with is the first.
    assert_eq!(found.prefixes[0], "m-f");
    assert_eq!((found.prefixes.len(), found.more), (MOST, 13));
    // Each is a prefix that `--only` takes.
    assert!(
        found
            .prefixes
            .iter()
            .all(|it| all.iter().any(|name| name.starts_with(it)))
    );
    assert!(near(&BTreeSet::new(), "f").prefixes.is_empty());
}
