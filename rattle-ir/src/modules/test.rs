use super::*;

fn of(files: &[(&str, &str)]) -> Vec<String> {
    let files = files
        .iter()
        .map(|it| (it.0.to_owned(), it.1.as_bytes().to_vec()));
    of_program(&files.collect()).into_iter().collect()
}

#[test]
fn only_what_the_library_does_not_name_is_the_program_s() {
    let files = [
        (
            "src/lib.rt",
            "//! See main.rt.\npub mod a; // Not mod cases.\n#[path = \"other/c.rt\"]\nmod x;",
        ),
        ("src/main.rt", "mod a;\nmod cases;"),
        (
            "src/a.rt",
            "pub(crate) mod deep { mod leaf; }\nmod folder;\nfn cases() {}",
        ),
        ("src/a/deep/leaf.rt", "include!(\"part.rt\");"),
        ("src/a/folder/mod.rt", ""),
        ("src/a/part.rt", ""),
        ("src/cases.rt", "mod below;"),
        ("src/cases/below.rt", "mod a;"),
        ("src/other/c.rt", ""),
        ("src/table.bin", ""),
    ];
    assert_eq!(
        of(&files),
        ["src/cases.rt", "src/cases/below.rt", "src/main.rt"]
    );
}

/// Whether the library names `src/a.rt` if this is all that its root has.
fn names_a(root: &str) -> bool {
    let files = [("src/lib.rt", root), ("src/main.rt", ""), ("src/a.rt", "")];
    !of(&files).contains(&"src/a.rt".to_owned())
}

#[test]
fn only_a_comment_hides_a_module() {
    for it in [
        r#"const URL: &str = "https://example.com"; mod a;"#,
        r#"const URL: &str = "/*"; mod a;"#,
        r#"const IT: &str = "\"//"; mod a;"#,
        r#"const IT: &str = "\\"; mod a;"#,
        "const IT: &str = \"a\n//\"; mod a;",
        r###"const IT: &str = r"\"; mod a;"###,
        r###"const IT: &str = r#""//"#; mod a;"###,
        r###"const IT: &[u8] = br##""#//"##; mod a;"###,
        r#"const IT: char = '"'; const URL: &str = "//"; mod a;"#,
        r#"const IT: char = '\''; const URL: &str = "//"; mod a;"#,
        r#"const IT: u8 = b'\\'; const URL: &str = "//"; mod a;"#,
        r#"const IT: [char; 2] = ['é','"']; const URL: &str = "//"; mod a;"#,
        r#"const IT: [char; 2] = ['🎉','"']; const URL: &str = "//"; mod a;"#,
        r#"fn f<'a,'b>(it: &'a str) {} const URL: &str = "//"; mod a;"#,
        "/* one /* two */ mod b; */ mod a;",
        "/*/ mod b; */ mod a;",
        "/***/ mod a;",
        "/* \" */ mod a;",
        "// \"\nmod a;",
        "// /*\nmod a;",
        "mod/* the first */a;",
        "mod // the first\na;",
        "#[path = \"a.rt\"] mod other;",
        "fn r() {} mod a;",
        "const IT: u8 = 1 / 2; mod a;",
    ] {
        assert!(names_a(it), "{it}");
    }
    for it in [
        "",
        "// mod a;",
        "//\"\n// mod a;",
        "/* mod a; */",
        "/* /* */ mod a; */",
        "/*/ mod a; */",
        "/* // */ // mod a;",
        r#"const URL: &str = "https://example.com"; // mod a;"#,
        r###"const IT: &str = r#"\"#; // mod a;"###,
        r#"const IT: char = '"'; // mod a;"#,
        r#"const IT: char = '\''; // mod a;"#,
        "fn f<'a>(it: &'a str) {} // mod a;",
        "/* mod a;",
    ] {
        assert!(!names_a(it), "{it}");
    }
}

#[test]
fn a_crate_with_one_root_has_no_such_files() {
    assert!(of(&[("src/lib.rt", ""), ("src/a.rt", "")]).is_empty());
    assert!(of(&[("src/main.rt", ""), ("src/a.rt", "")]).is_empty());
}

#[test]
fn a_declaration_without_a_body_is_seen() {
    let foreign = [
        "unsafe extern \"C\" {",
        "extern\n\"Rust\" {}",
        "extern {",
        "extern /* a comment */ \"C\" {",
        "extern \"Rattle\" {} extern \"C\" fn f() {}",
        // Rattle's own names and spaces are ASCII, so none of these goes on or is skipped.
        "extern\u{e9} \"C\"",
        "extern\u{b}\"Rattle\"",
        "extern\u{a0}\"Rattle\"",
    ];
    for it in foreign {
        assert!(declares_foreign(it.as_bytes()), "{it}");
        assert!(needs_image(it.as_bytes()), "{it}");
    }
    // A library's proof takes these as given too, but a program of it can have the bodies.
    for it in [
        "extern /* nested /* comment */ */ // ABI\n \"Rattle\" {}",
        "unsafe extern \"Rattle\" {",
        "extern\r\n\t\u{c}\"Rattle\" {",
    ] {
        assert!(declares_foreign(it.as_bytes()), "{it}");
        assert!(!needs_image(it.as_bytes()), "{it}");
    }
    for it in [
        "external \"C\"",
        "fn f() {}",
        "",
        "is_extern",
        "3extern",
        "extern_",
        "// no extern",
        "/* /* */ extern */",
        r#""extern \"C\"""#,
        r##"br#"extern "Rust""#"##,
    ] {
        assert!(!declares_foreign(it.as_bytes()), "{it}");
        assert!(!needs_image(it.as_bytes()), "{it}");
    }
    // Which is no text at all.
    assert!(needs_image(b"extern\xff\"Rattle\""));
}

#[test]
fn ant_comments_are_only_comments_inside_specification_clauses() {
    let with_quote = b"fn f() requires { -- \"\n } extern \"C\" {}";
    assert!(declares_foreign(with_quote));
    assert!(needs_image(with_quote));

    let nested = b"fn f() ensures { {- \" {- nested -} -} } extern \"C\" {}";
    assert!(declares_foreign(nested));
    assert!(needs_image(nested));

    let normal_rust = b"fn f() { if neg {-x} else {x} } extern \"C\" {}";
    assert!(declares_foreign(normal_rust));
    assert!(needs_image(normal_rust));

    let clause_word_in_rust =
        b"struct Rule { requires: bool } impl Rule { fn f(neg: bool, x: i32) -> i32 { if neg {-x} else {x} } } extern \"C\" {}";
    assert!(declares_foreign(clause_word_in_rust));
    assert!(needs_image(clause_word_in_rust));
}

#[test]
fn for_tests_paths_match_rattle() {
    for (path, expected) in [
        ("proofs/ForTests.antt", true),
        ("proofs/ForTests/Sub.antt", true),
        ("src/ForTests/Helper.rt", false),
        ("specs/ForTests.antt", true),
        ("lemmas/ForTests/L.antt", true),
        ("proofs/sub/ForTests.antt", true),
        ("proofs/ForTestsExtra.antt", false),
        ("proofs/MyForTests.antt", false),
        ("proofs/ForTests.antt/Sub.antt", false),
    ] {
        assert_eq!(is_for_tests(path), expected, "{path}");
    }
}
