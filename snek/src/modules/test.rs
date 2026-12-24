use super::*;

fn of(files: &[(&str, &str)]) -> Vec<String> {
    let files = files.iter().map(|it| (it.0.to_owned(), it.1.to_owned()));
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

#[test]
fn a_crate_with_one_root_has_no_such_files() {
    assert!(of(&[("src/lib.rt", ""), ("src/a.rt", "")]).is_empty());
    assert!(of(&[("src/main.rt", ""), ("src/a.rt", "")]).is_empty());
}
