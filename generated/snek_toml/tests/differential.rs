//! Compare all values and keys, including array order and IEEE 754 bits.
//! In particular, a parser returning the original source cannot pass this check.
#![cfg(not(miri))]

use std::process::Command;
use toml::Value;
use toml_edit::DocumentMut;

fn drive(op: u8, text: &str) -> Vec<u8> {
    snek_toml::replay(&[&[op], text.as_bytes()].concat())
}

fn count(bytes: &mut &[u8]) -> usize {
    u64::from_le_bytes(bytes.split_off(..8).unwrap().try_into().unwrap())
        .try_into()
        .unwrap()
}

fn string<'a>(bytes: &mut &'a [u8]) -> &'a str {
    let len = count(bytes);
    std::str::from_utf8(bytes.split_off(..len).unwrap()).unwrap()
}

fn compare(bytes: &mut &[u8], expected: &Value) {
    let tag = *bytes.split_off_first().unwrap();
    match (tag, expected) {
        (b's', Value::String(s)) => assert_eq!(string(bytes), s),
        (b'd', Value::Datetime(d)) => {
            assert_eq!(&string(bytes).parse::<toml::value::Datetime>().unwrap(), d)
        }
        (b'i', Value::Integer(n)) => assert_eq!(bytes.split_off(..8).unwrap(), n.to_le_bytes()),
        (b'f', Value::Float(n)) => {
            let value = f64::from_le_bytes(bytes.split_off(..8).unwrap().try_into().unwrap());
            assert!(value.to_bits() == n.to_bits() || value.is_nan() && n.is_nan());
        }
        (b'y', Value::Boolean(true)) | (b'n', Value::Boolean(false)) => {}
        (b'a', Value::Array(items)) => {
            assert_eq!(count(bytes), items.len());
            for item in items {
                compare(bytes, item);
            }
        }
        (b't', Value::Table(table)) => {
            assert_eq!(count(bytes), table.len());
            let mut keys = table.keys().collect::<Vec<_>>();
            keys.sort();
            for key in keys.into_iter().rev() {
                assert_eq!(string(bytes), key);
                compare(bytes, &table[key]);
            }
        }
        _ => panic!("expected {expected:?}, got tag {}", tag as char),
    }
}

fn agree(text: &str, name: &str) {
    let output = drive(b'v', text);
    let mut bytes = &output[..];
    let table = toml::from_str::<toml::Table>(text).unwrap();
    assert!(!bytes.is_empty(), "refused {name}");
    compare(&mut bytes, &Value::Table(table));
    assert!(bytes.is_empty(), "extra values for {name}");
}

#[test]
fn manifests() {
    let root = std::path::Path::new("../..");
    let files = Command::new("git")
        .current_dir(root)
        .args([
            "ls-files",
            "-zco",
            "--exclude-standard",
            "--",
            "Cargo.toml",
            "snek.toml",
            "*/Cargo.toml",
            "*/snek.toml",
        ])
        .output()
        .unwrap();
    assert!(files.status.success());
    let names = std::str::from_utf8(&files.stdout).unwrap();
    let mut counts = [0, 0];
    for name in names.split_terminator('\0') {
        let path = root.join(name);
        // Git lists unstaged deletions until they are removed from the index.
        if !path.try_exists().unwrap() {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{name}: {e}"));
        counts[usize::from(name.ends_with("Cargo.toml"))] += 1;
        agree(&text, name);
    }
    assert!(counts.iter().all(|n| *n > 1));
    eprintln!("{} snek.toml, {} Cargo.toml", counts[0], counts[1]);
}

#[test]
fn values_and_tables() {
    for text in [
        "",
        "# comment\r\n\t",
        "x=[1, 'z', false, [ ], { a.b=1, a.c=2 }, # comment\n]",
        "x=[+1, -0, -9_223_372_036_854_775_808,0xbeef,0o777,0b1_0,1.2_3e-4,+inf,-inf,nan,-nan]",
        "x=[00:01:02, 23:59:59.123,2000-02-29,2000-02-29 12:00:00,1979-05-27T07:32:00-07:00,1979-05-27t07:32:00z]",
        "['a.b'.\"🦀\"]\n'' = \"\\u03b1\\U0001F980\"\n'β'='é'",
        "x=\"\"\"\r\na \\  \r\n  \r\n b\r\nc\"\"\"\"\"\ny='''\nraw\\text''''",
        "[a.b.c]\nx=1\n[a]\ny=2\n[a.b]\nz=3",
        "[[fruit]]\nname='a'\n[fruit.physical]\ncolor='red'\n[[fruit.kind]]\nn=0\n[[fruit]]\nname='b'",
        "a.b.c=1\na.b.d=2\n[a.b.e]\nf=true",
    ] {
        agree(text, text);
    }
}

#[test]
fn invalid() {
    for text in [
        "a=1\na=1",
        "a=1\n'a'=2",
        "[a]\n[a]",
        "a.b=1\n[a]",
        "a=[]\n[[a]]",
        "[a]\n[[a]]",
        "a={}\na.x=2",
        "a={b=2,b=3}",
        "a=1\na.b=2",
        "[a.b]\n[a]\nb.x=1",
        "x=1 y=2",
        "x=",
        "x=.1",
        "x=01",
        "x=0x",
        "x=0x+1",
        "x=-0b1",
        "x=0o8",
        "x=1_",
        "x=1__0",
        "x=0x_1",
        "x=+01",
        "x=1.e3",
        "x=2e_1",
        "x=1e+",
        "x=9223372036854775808",
        "x=2023-02-29",
        "x=1900-02-29",
        "x=2024-04-31",
        "x=2024-01-00",
        "x=24:00:00",
        "x=12:60:00",
        "x=12:30:05Z",
        "x=1999-12-31T01:01:01+25:00",
        "x=12:00:01.",
        "x=\"\\uD800\"",
        "x=\"\\U00110000\"",
        "x='\n'",
        "x=\"\\q\"",
        "x=\"a\x7f\"",
        "x=1 # \x01",
        "x=[1,,2]",
        "x=[1",
        "x=1\ry=2",
        "x=\"\"\"\\  t\"\"\"",
    ] {
        assert!(
            toml::from_str::<toml::Table>(text).is_err(),
            "oracle accepted {text:?}"
        );
        assert!(drive(b'v', text).is_empty(), "accepted {text:?}");
    }
    // The workspace oracle accepts TOML 1.1. Keep the requested 1.0 grammar here.
    for text in [
        "x=12:00",
        "x={a=1,}",
        "x={\na=1}",
        "x=\"\\x41\"",
        "x=\"\\e\"",
    ] {
        assert!(drive(b'v', text).is_empty(), "accepted {text:?}");
    }
    assert!(snek_toml::replay(b"vx='\xff'").is_empty());
}

#[test]
fn strict_extraction() {
    let valid = "[package]\nname='crate'\nedition=2024\npublish=false\nkeywords=['a']";
    assert_eq!(drive(b's', valid), b"crate");
    for bad in [
        format!("{valid}\nextra=0"),
        format!("bad=true\n{valid}"),
        valid.replace("2024", "'2024'"),
        valid.replace("name=", "missing="),
        valid.replace("['a']", "[1]"),
    ] {
        assert!(drive(b's', &bad).is_empty());
    }
}

fn edit(source: &str, edits: &[(&[&str], &str)]) {
    let mut expected = source.parse::<DocumentMut>().unwrap();
    let mut script = Vec::new();
    for (path, replacement) in edits {
        let mut entry = expected.as_item_mut();
        for key in *path {
            entry = entry.get_mut(key).unwrap();
        }
        let value = entry.as_value_mut().unwrap();
        let decor = value.decor().clone();
        *value = toml_edit::Value::from(*replacement);
        *value.decor_mut() = decor;
        script.push(format!("{}\0{replacement}", path.join("\0")));
    }
    let request = format!("{}\0\0{source}", script.join("\n"));
    assert_eq!(
        String::from_utf8(drive(b'e', &request)).unwrap(),
        expected.to_string()
    );
}

#[test]
fn release_bumps() {
    // ROOT and GAMMA from snek-release/tests/bump.rs.
    edit(
        "\n[workspace.dependencies]\n# Shared requirement.\nalpha = { path = \"alpha\", version = \"0.1.0\" } # trailing\n",
        &[(&["workspace", "dependencies", "alpha", "version"], "0.2.0")],
    );
    edit(
        "\n# The pin stays a pin.\n[dependencies]\nalpha = { path = \"../alpha\", version = \"=0.1.0\" }\n\n[lib]\ncrate-type = [\"staticlib\", \"rlib\"]\n",
        &[(&["dependencies", "alpha", "version"], "=0.2.0")],
    );
    edit(
        "[package]\nname = 'α'\nversion  = '0.1.0'  # one\n[workspace.package]\nversion = \"1\"\n[release]\npolicy = { default = 'fix' } # keep\n[dependencies]\n'with.dot' = '1'\n",
        &[
            (&["release", "policy", "default"], "additive"),
            (&["workspace", "package", "version"], "2.1.0"),
            (&["package", "version"], "0.2.0"),
            (&["dependencies", "with.dot"], "^2.0"),
            (&["package", "version"], "10.0.0"),
        ],
    );
    assert!(drive(b'e', "key\0value\0\0key=1").is_empty());
    assert!(drive(b'e', "key\0value\0\0other='missing'").is_empty());
}

fn drive_limits(bytes_limit: usize, depth_limit: usize, text: &str) -> Vec<u8> {
    let mut input = vec![b'l'];
    input.extend_from_slice(&(bytes_limit as u64).to_le_bytes());
    input.extend_from_slice(&(depth_limit as u64).to_le_bytes());
    input.extend_from_slice(text.as_bytes());
    snek_toml::replay(&input)
}

fn span_slice<'a>(source: &'a str, path: &[&str]) -> &'a str {
    let request = format!("{}\0\0{source}", path.join("\0"));
    let out = drive(b'p', &request);
    assert_eq!(
        out.len(),
        16,
        "span lookup failed for {path:?} in {source:?}"
    );
    let start = u64::from_le_bytes(out[0..8].try_into().unwrap()) as usize;
    let end = u64::from_le_bytes(out[8..16].try_into().unwrap()) as usize;
    &source[start..end]
}

#[test]
fn limits_accept_at_boundary_and_refuse_past() {
    let scalar = "x = 42";
    assert!(!drive_limits(scalar.len(), 0, scalar).is_empty());
    assert!(drive_limits(scalar.len() - 1, 0, scalar).is_empty());

    // Array nesting at exact boundary and one past.
    assert!(drive_limits(64, 0, "x = []").is_empty());
    assert!(!drive_limits(64, 1, "x = [1]").is_empty());
    assert!(drive_limits(64, 1, "x = [[]]").is_empty());
    assert!(!drive_limits(64, 2, "x = [[]]").is_empty());
    assert!(drive_limits(64, 2, "x = [[[]]]").is_empty());

    // Inline table nesting at exact boundary and one past.
    assert!(drive_limits(64, 0, "x = {}").is_empty());
    assert!(!drive_limits(64, 1, "x = { a = 1 }").is_empty());
    assert!(drive_limits(64, 1, "x = { a = {} }").is_empty());
    assert!(!drive_limits(64, 2, "x = { a = { b = 1 } }").is_empty());
    assert!(drive_limits(64, 2, "x = { a = { b = {} } }").is_empty());

    // Dotted keys and headers count toward depth too.
    assert!(!drive_limits(64, 1, "a.b = 1").is_empty());
    assert!(drive_limits(64, 1, "a.b.c = 1").is_empty());
    assert!(!drive_limits(64, 2, "[a]\nx = [1]").is_empty());
    assert!(drive_limits(64, 2, "[a]\nx = [[]]").is_empty());

    // Default Document::parse refuses deeply nested adversarial inputs (> 128).
    let deep_array = format!("x = {}1{}", "[".repeat(129), "]".repeat(129));
    assert!(drive(b'v', &deep_array).is_empty());
    let at_default_array = format!("x = {}1{}", "[".repeat(128), "]".repeat(128));
    assert!(!drive(b'v', &at_default_array).is_empty());

    let deep_table = format!("x = {}1{}", "{ a = ".repeat(129), " }".repeat(129));
    assert!(drive(b'v', &deep_table).is_empty());
    let at_default_table = format!("x = {}1{}", "{ a = ".repeat(128), " }".repeat(128));
    assert!(!drive(b'v', &at_default_table).is_empty());
}

#[test]
fn array_and_inline_table_spans() {
    let source = concat!(
        "empty_arr = []\n",
        "arr = [1, 2, 3]\n",
        "trailing = [\n  1, # comment\n  2,\n]\n",
        "empty_tbl = {}\n",
        "tbl = { a = 1, inner = [4, { b = 'ok' }] }\n",
    );
    assert_eq!(span_slice(source, &["empty_arr"]), "[]");
    assert_eq!(span_slice(source, &["arr"]), "[1, 2, 3]");
    assert_eq!(
        span_slice(source, &["trailing"]),
        "[\n  1, # comment\n  2,\n]"
    );
    assert_eq!(span_slice(source, &["empty_tbl"]), "{}");
    assert_eq!(
        span_slice(source, &["tbl"]),
        "{ a = 1, inner = [4, { b = 'ok' }] }"
    );
    assert_eq!(span_slice(source, &["tbl", "inner"]), "[4, { b = 'ok' }]");
    // Header tables, dotted-key parents, and arrays of tables have no contiguous source span.
    assert!(drive(b'p', "package\0\0[package]\nname = 'demo'\n").is_empty());
    assert!(drive(b'p', "a\0\0a.b = 1\n").is_empty());
    assert!(drive(b'p', "items\0\0[[items]]\nx = 1\n").is_empty());
}
