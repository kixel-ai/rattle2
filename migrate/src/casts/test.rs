use super::*;
use crate::strip::test::Folder;
use std::fmt::Write;
use std::process::Command;

/// What Rattle prints about `before.rt`.
#[test]
fn casts_say_what_they_lose() {
    let folder = Folder::new("casts", &[("cst/src/lib.rt", include_str!("before.rt"))]);
    let outcome = run(&folder.path().join("cst"), include_str!("log.txt")).unwrap();
    assert_eq!(folder.all("cst/src")[0].1, include_str!("after.rt"));
    let left: Vec<_> = outcome
        .left
        .iter()
        .map(|it| it.rsplit_once("lib.rt:").unwrap().1)
        .collect();
    assert_eq!(
        left,
        [
            "27: Rattle has no function that rounds an u64 to an f64",
            "30: it has to fit a `usize`, which may have 32 bits unless the crate has `#![targets(..)]`",
            "8: 1 of 2 casts to u16 lose something, so give each its own line",
        ]
    );
}

/// Compiles each form for integers, and compares it with Rust's own cast.
#[test]
fn a_form_gives_what_rust_does() {
    let types = [
        ("8", 8),
        ("16", 16),
        ("32", 32),
        ("64", 64),
        ("128", 128),
        ("size", 64),
    ];
    // The numbers at the edges of each type.
    let edges = types.iter().flat_map(|it| [it.1 - 1, it.1 % 128]);
    let edges = edges.flat_map(|bits| [-1, 0, 1].map(|it| (1i128 << bits).wrapping_add(it)));
    let mut numbers: Vec<_> = edges
        .flat_map(|it| [it, it.wrapping_neg()])
        .chain([0, 0x5555 << 70 | 0x1234_5678_9abc])
        .collect();
    numbers.sort();
    numbers.dedup();
    let mut program = format!(
        "const NUMBERS: [i128; {}] = {numbers:?};\nfn main() {{\n",
        numbers.len()
    );
    let mut count = 0;
    for ((from, from_bits), (to, to_bits)) in types.iter().flat_map(|it| types.map(|to| (*it, to)))
    {
        for (from_sign, to_sign) in [("u", "u"), ("u", "i"), ("i", "u"), ("i", "i")] {
            // Some types hold all numbers of the other. An `i128` has no form, and neither has a cast that would need a
            // `usize` of 64 bits.
            let is_exact = to_bits > from_bits && from_sign == "u"
                || from_sign == to_sign && to_bits >= from_bits;
            let is_size = from_sign == "u" && from == "128" && to_sign == "u" && to == "size";
            if is_exact || is_size || from_sign == "i" && from == "128" && to != "128" {
                continue;
            }
            let kind = if from_sign == "u" {
                From::Unsigned
            } else {
                From::Signed
            };
            let (from, to) = (format!("{from_sign}{from}"), format!("{to_sign}{to}"));
            let (before, after) = form(kind, &to).unwrap_or_else(|| panic!("{from} to {to}"));
            writeln!(
                program,
                "    for x in NUMBERS.map(|it| it as {from}) {{ \
                 assert_eq!({before}x{after}, x as {to}, \"{from} to {to}\"); }}"
            )
            .unwrap();
            count += 1;
        }
    }
    program.push_str("}\n");
    assert_eq!(count, 75);

    let folder = Folder::new("forms", &[("main.rs", &program)]);
    let rustc = std::env::var_os("RUSTC").unwrap_or("rustc".into());
    let compiled = Command::new(rustc)
        .args(["--edition=2024", "-Awarnings", "-o"])
        .args([folder.path().join("main"), folder.path().join("main.rs")])
        .status();
    assert!(compiled.unwrap().success());
    assert!(
        Command::new(folder.path().join("main"))
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn an_unknown_goal_is_left() {
    assert!(read("args.x < limit").is_err());
    assert!(read("FitsUnsigned (other u8) args.x").is_err());
    assert_eq!(form(From::Signed, "i64"), None);
}
