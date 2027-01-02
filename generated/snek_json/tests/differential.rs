//! serde_json is an oracle for the generated code only. No proof compares the two languages.
#![cfg(not(miri))]

use serde_json::Value;

fn drive(op: u8, input: &[u8]) -> Vec<u8> {
    snek_json::replay(&[&[op], input].concat())
}

fn agree(input: &[u8]) {
    let expected = serde_json::from_slice::<Value>(input);
    assert_eq!(snek_json::scan(input) != 0, expected.is_ok(), "{input:?}");
    let output = drive(b'v', input);
    assert_eq!(drive(b's', input), output);
    match expected {
        Ok(value) => {
            let actual: Value = serde_json::from_slice(&output).unwrap();
            assert_eq!(actual, value, "{input:?}");
        }
        Err(_) => assert!(output.is_empty(), "{input:?} accepted as {output:?}"),
    }
}

#[test]
fn grammar_and_unicode() {
    for input in [
        r#" {"key":[null, true, false, -12, 0.5e-3, "a\\b\/\f\b\r\n\t\u0000\uD83D\uDE80", "世界"]} "#,
        r#""\uD7FF\uE000\uDBFF\uDFFF""#,
        r#""\uD800""#,
        r#""\uDC00""#,
        r#""\uD800\uD800""#,
        r#""\uD800\u0041""#,
        r#""\u123x""#,
        r#""\x41""#,
        r#""\u12""#,
        r#""\v""#,
        "",
        "  ",
        "nul",
        "null 1",
        "True",
        "NaN",
        "inf",
        "1e309",
        "-1e99999999",
        "-0",
        "-0e-10000",
        "1e-999999999",
        "0.12",
        "-1.0e+22",
        "18446744073709551616",
        "-9223372036854775809",
        "-9223372036854775808",
        "18446744073709551615",
        "00",
        "+1",
        ".0",
        "1.",
        "0x1",
        "--1",
        "1e",
        "1.e2",
        "1e+",
        "[-,]",
        "[,]",
        "[1,]",
        "[0 1]",
        "[}",
        "{]",
        "{foo:0}",
        r#"{"a":0,}"#,
        r#"{"x":1,"x":2}"#,
        r#"{"x" 1}"#,
        r#"{"x":}"#,
        "null\u{b}",
        "\"\n\"",
        "\"\0\"",
        "/* x */null",
    ] {
        agree(input.as_bytes());
    }
    for bad in [
        b"\"\xff\"".as_slice(),
        b"\"\xed\xa0\x80\"",
        b"\"\xf4\x90\x80\x80\"",
        b"\"\xc0\x80\"",
    ] {
        agree(bad);
    }
    for file in [
        include_bytes!("../../../mir2llvm/src/mir2llvm_wasm_rt.rpkg.json").as_slice(),
        include_bytes!("../../../mir2llvm/src/mir2llvm_wide.rpkg.json"),
    ] {
        agree(file);
    }
}

#[test]
fn float_bits() {
    let mut bits = 42u64;
    for n in [
        0.,
        -0.,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
        f64::MIN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ]
    .into_iter()
    .chain((0..4096).map(|_| {
        bits = bits.wrapping_mul(6364136223846793005).wrapping_add(1);
        f64::from_bits(bits)
    })) {
        let encoded = drive(b'f', &n.to_le_bytes());
        if n.is_finite() {
            assert_eq!(
                serde_json::from_slice::<f64>(&encoded).unwrap().to_bits(),
                n.to_bits()
            );
            let from_rust = drive(b'v', &serde_json::to_vec(&n).unwrap());
            assert_eq!(
                serde_json::from_slice::<f64>(&from_rust).unwrap().to_bits(),
                n.to_bits()
            );
        } else {
            assert!(encoded.is_empty());
        }
    }
}

#[test]
fn bounds_positions_and_subtrees() {
    let deep = format!("{}null{}", "[".repeat(100_000), "]".repeat(100_000));
    assert_eq!(drive(b'v', deep.as_bytes()), deep.as_bytes());
    assert_eq!(drive(b'd', b"[1]"), b"[1]");
    assert!(drive(b'd', b"[[]]").is_empty());
    assert!(drive(b'b', b"true").is_empty());
    assert!(drive(b'w', b"true").is_empty());
    assert_eq!(
        drive(b'k', br#"{"key":1,"nested":{"key":2},"key":[3]}"#),
        b"[3]"
    );
    for (input, location) in [
        (b"[\n ?]".as_slice(), [3u64, 2, 2]),
        (br#""\q""#, [2, 1, 3]),
        (br#""\u12q4""#, [5, 1, 6]),
        (br#""\uD800\u0041""#, [9, 1, 10]),
        (b"[\r\n  \"a\xff\"]", [7, 2, 5]),
        (b"[}", [1, 1, 2]),
        (b"[1,\n", [4, 2, 1]),
    ] {
        assert_eq!(
            drive(b'e', input),
            location.map(u64::to_le_bytes).concat(),
            "{input:?}"
        );
    }
}

#[test]
fn compact_control_escapes_match_serde_json() {
    for byte in 0u8..=0x7f {
        let s = (byte as char).to_string();
        let expected = serde_json::to_string(&s).unwrap();
        let actual = drive(b'v', expected.as_bytes());
        assert_eq!(
            actual,
            expected.as_bytes(),
            "byte 0x{byte:02x}: got {:?}, expected {:?}",
            String::from_utf8_lossy(&actual),
            expected
        );
    }
    let mixed = "\x08\x0c\n\r\t\x00\x0b\x1f\"\\/hello 世界";
    let expected = serde_json::to_string(mixed).unwrap();
    assert_eq!(expected, r#""\b\f\n\r\t\u0000\u000b\u001f\"\\/hello 世界""#);
    assert_eq!(drive(b'v', expected.as_bytes()), expected.as_bytes());
    assert_eq!(drive(b's', expected.as_bytes()), expected.as_bytes());
}
