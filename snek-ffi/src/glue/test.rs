use super::*;

fn files() -> Files {
    [
        ("a_py/snek.toml", "# Head.\ndeps = []\n\n[c]\n"),
        ("a_py/src/main.rt", "fn main() {}\n"),
        ("a_pyraw/snek.toml", "# Head.\ndeps = []\n"),
        ("a_pyraw/src/lib.rt", ""),
    ]
    .map(|(path, text)| (path.to_owned(), text.to_owned()))
    .into()
}

fn lines(files: &Files) -> String {
    let sources = files.iter().filter(|it| is_source(&it.0));
    sources
        .map(|(path, text)| format!("{}  rattle/{path}\n", hash(text)))
        .collect()
}

#[test]
fn a_mark_is_a_key_of_the_file_and_changes_no_source() {
    let (before, mut after) = (files(), files());
    mark(&mut after, "snek-ffi/replay/a", Caller::Python);
    assert_eq!(lines(&before), lines(&after));
    for ((path, before), (_, after)) in before.iter().zip(&after) {
        assert_eq!(path.ends_with("/snek.toml"), is_marked(after));
        assert!(!is_marked(before));
        if is_marked(after) {
            let found: toml::Table = toml::from_str(after).unwrap();
            assert_eq!(
                found["generated"]["from"].as_str(),
                Some("snek-ffi/replay/a")
            );
            assert_eq!(found["generated"]["lang"].as_str(), Some("python"));
            assert!(found.contains_key("deps"));
        }
    }
}

#[test]
fn only_the_very_files_that_were_proven_are_attested() {
    let all = files();
    // What else a proof reads is no matter of these.
    let proven = format!(
        "{0}  snek.toml\n{0}  SNEK_PRINT_DIGEST\n{0}  rattle/a/src/lib.rt\n{0}  rattle/a_pyra/src/lib.rt\n{1}",
        "0".repeat(64),
        lines(&all)
    );
    assert!(unattested(&all, &proven, "rattle").is_empty());

    let mut edited = files();
    edited[3].1.push(' ');
    assert_eq!(
        unattested(&edited, &proven, "rattle"),
        ["a_pyraw/src/lib.rt"]
    );

    let mut more = files();
    more.push(("a_py/proofs/Lib.antt".to_owned(), String::new()));
    assert_eq!(
        unattested(&more, &proven, "rattle"),
        ["a_py/proofs/Lib.antt"]
    );

    let left = format!("{proven}{}  rattle/a_py/src/old.rt\n", "0".repeat(64));
    assert_eq!(unattested(&all, &left, "rattle"), ["a_py/src/old.rt"]);
    // Nor of another folder with crates.
    assert_eq!(unattested(&all, &proven, "crates").len(), 2);
    assert_eq!(unattested(&all, "", "rattle").len(), 2);
}

#[test]
fn a_root_level_glue_crate_matches_repo_relative_sources() {
    let all: Files = [
        ("demo_py/snek.toml", ""),
        ("demo_py/src/lib.rt", "fn f() {}"),
    ]
    .map(|(path, text)| (path.to_owned(), text.to_owned()))
    .into();
    let source = format!("{}  demo_py/src/lib.rt\n", hash("fn f() {}"));
    assert!(unattested(&all, &source, "").is_empty());
}
