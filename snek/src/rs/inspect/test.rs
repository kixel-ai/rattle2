use super::*;

const PATH: &str = "target/release/build/slab/c76c2006/out/mir.rs";

/// A function, and the file and the line of each of its statements.
type Written<'a> = (&'a str, &'a [Option<(&'a str, usize)>]);

/// Lines whose map and places are these, of a file of generated Rust at [`PATH`].
fn lines(map: &str, places: &[Written]) -> Lines {
    let place = |it: &Option<(&str, usize)>| {
        it.map(|(name, line)| Place {
            file: PathBuf::from("/nowhere").join(name),
            name: name.to_owned(),
            line,
        })
    };
    let places = places.iter();
    let places =
        places.map(|(function, own)| ((*function).to_owned(), own.iter().map(place).collect()));
    let map = Map::parse(map).expect("it's a map");
    Lines {
        maps: [(PATH.to_owned(), Some(("slab".to_owned(), map)))].into(),
        places: [("slab".to_owned(), places.collect())].into(),
    }
}

fn head() -> Lines {
    lines(
        "10 slab::f\n- 0 1\n20 slab::g\n- 0\n20 slab::h\n- 0\n",
        &[
            ("slab::f", &[Some(("rattle/slab/src/store.rt", 7)), None]),
            ("slab::g", &[Some(("rattle/slab/src/store.rt", 8))]),
            ("slab::h", &[Some(("library/core/src/slice/index.rt", 62))]),
        ],
    )
}

#[track_caller]
fn shows(line: &str, expected: &str) {
    let text = beside(line, &head(), None);
    assert_eq!(text.lines().next(), Some(expected));
}

#[test]
fn a_line_of_rust_has_its_line_of_rattle_beside_it() {
    shows(
        &format!("  21026  32  cmp %r13,0x40(%rbx)  ({PATH}:11)"),
        "  21026  32  cmp %r13,0x40(%rbx)  (slab/mir.rs:11 ← rattle/slab/src/store.rt:7)",
    );
    shows(
        &format!("| {PATH}:11 | `if _8 {{` | 234 |"),
        "| slab/mir.rs:11 ← rattle/slab/src/store.rt:7 | `if _8 {` | 234 |",
    );
    shows(
        "20f60 push %rbp (benches/slab.rs:86)",
        "20f60 push %rbp (benches/slab.rs:86)",
    );
}

#[test]
fn a_line_with_no_known_source_says_so_and_names_its_function() {
    let unknown = "(slab/mir.rs:12 ← no line of Rattle, in slab::f)";
    shows(&format!("({PATH}:12)"), unknown);
    // The head of a function.
    shows(&format!("({PATH}:10)"), &unknown.replace("12", "10"));
    // Before all functions, and what swole gives a line that it doesn't know.
    shows(&format!("({PATH}:3)"), "(slab/mir.rs:3)");
    shows(&format!("({PATH}:0)"), "(slab/mir.rs:0)");
}

#[test]
fn a_line_of_two_functions_that_are_one_has_both() {
    shows(
        &format!("({PATH}:21)"),
        "(slab/mir.rs:21 ← rattle/slab/src/store.rt:8 and library/core/src/slice/index.rt:62)",
    );
}

#[test]
fn what_a_diff_takes_away_is_the_bases() {
    let base = lines(
        "11 slab::f\n0\n",
        &[("slab::f", &[Some(("rattle/slab/src/old.rt", 3))])],
    );
    let text = format!("```diff\n-({PATH}:11)\n+({PATH}:11)\n```\n-({PATH}:11)");
    let text = beside(&text, &head(), Some(&base));
    let lines: Vec<_> = text.lines().take(5).collect();
    assert_eq!(
        lines,
        [
            "```diff",
            "-(slab/mir.rs:11 ← rattle/slab/src/old.rt:3)",
            "+(slab/mir.rs:11 ← rattle/slab/src/store.rt:7)",
            "```",
            "-(slab/mir.rs:11 ← rattle/slab/src/store.rt:7)",
        ]
    );
    assert!(text.ends_with(&format!("\nslab/mir.rs is {PATH}\n")));
}

/// swole compares lines by their number, and in one build that can be another function's.
#[test]
fn a_row_of_two_builds_has_the_line_of_each() {
    let base = lines(
        "11 slab::f\n0 0\n",
        &[("slab::f", &[Some(("rattle/slab/src/store.rt", 7))])],
    );
    let text = format!("| {PATH}:11 | 4 → 0 |\n| {PATH}:12 | 4 → 5 |\n| {PATH}:21 | 0 → 1 |");
    let text = beside(&text, &head(), Some(&base));
    let rows: Vec<_> = text.lines().take(3).collect();
    assert_eq!(
        rows,
        [
            "| slab/mir.rs:11 ← rattle/slab/src/store.rt:7 | 4 → 0 |",
            "| slab/mir.rs:12 ← no line of Rattle, in slab::f, and in the base ← rattle/slab/src/store.rt:7 | 4 → 5 |",
            "| slab/mir.rs:21 ← rattle/slab/src/store.rt:8 and library/core/src/slice/index.rt:62, and in the base \
             from elsewhere | 0 → 1 |",
        ]
    );
}

#[test]
fn a_build_without_a_map_shows_no_source_and_says_why() {
    let mut old = head();
    old.maps.insert(PATH.to_owned(), None);
    let text = format!("```diff\n-({PATH}:11)\n```");
    let text = beside(&text, &head(), Some(&old));
    assert!(text.contains("-(slab/mir.rs:11)\n"), "{text}");
    assert!(
        text.contains("before `mir2rs` wrote where its lines are from"),
        "{text}"
    );
}

#[test]
fn a_build_folder_is_of_one_package() {
    assert!(is_build_of(PATH, "slab"));
    assert!(is_build_of(
        "target/release/build/slab-c76c2006/out/mir.rs",
        "slab"
    ));
    assert!(!is_build_of(
        "target/release/build/slab-simd-c76c2006/out/mir.rs",
        "slab"
    ));
    assert!(!is_build_of(
        "target/release/build/slabs-c76c2006/out/mir.rs",
        "slab"
    ));
    assert!(!is_build_of("slab/src/mir.rs", "slab"));
}

#[test]
fn the_bases_worktree_is_swoles_own_of_that_commit() {
    let list = "worktree /home/me/rattle2\nHEAD aaaa\nbranch refs/heads/main\n\n\
         worktree /home/me/.cache/swole/rattle2-0123\nHEAD bbbb\ndetached\n\n\
         worktree /home/me/.cache/swole/rattle2-other-0123\nHEAD aaaa\ndetached\n\n\
         worktree /home/me/elsewhere/rattle2-0123\nHEAD aaaa\ndetached\n";
    let found = |commit| worktree(list, "rattle2", commit);
    let swoles = PathBuf::from("/home/me/.cache/swole/rattle2-0123");
    assert_eq!(found("bbbb"), Some(swoles));
    assert_eq!(found("aaaa"), None);
}

fn roots() -> Roots {
    let ours = (PathBuf::from("/repo/rattle/slab"), "rattle/slab".to_owned());
    let library = (PathBuf::from("/theirs/library"), "library".to_owned());
    vec![
        ("/crates/slab/".to_owned(), ours),
        ("/rattle/rattle/library/".to_owned(), library),
    ]
}

#[test]
fn a_mark_leads_to_the_line_that_the_compiler_says() {
    let lines = "fn 1f slab::f\n/crates/slab/src/store.rt\n100 7\n101 9\n\
                 fn 2f core::g\n/rattle/rattle/library/core/src/num.rt\n5 3\n";
    let marks = [
        ("slab::f", vec![Some(101), None, Some(102), Some(100)]),
        ("core::g", vec![Some(5)]),
        // Nothing says where it is.
        ("slab::unknown", vec![Some(100)]),
    ];
    let marks = marks.map(|it| (it.0.to_owned(), it.1));
    let places = joined(marks.into(), lines, &roots()).expect("it's what the compiler writes");
    let line = |it: &Option<Place>| it.as_ref().map(|it| it.line);
    let of_f: Vec<_> = places["slab::f"].iter().map(line).collect();
    assert_eq!(of_f, [Some(9), None, None, Some(7)]);
    let expected = Place {
        file: "/theirs/library/core/src/num.rt".into(),
        name: "library/core/src/num.rt".to_owned(),
        line: 3,
    };
    assert_eq!(places["core::g"], [Some(expected)]);
    assert!(!places.contains_key("slab::unknown"));
}

#[test]
fn two_functions_with_one_name_are_told_apart_or_have_no_line() {
    let lines = "fn 1f slab::f\n/crates/slab/src/a.rt\n100 7\nfn 2f slab::f\n/crates/slab/src/b.rt\n100 8\n";
    let marks = ["slab::f", "slab::f#2f"].map(|it| (it.to_owned(), vec![Some(100)]));
    let places = joined(marks.into(), lines, &roots()).expect("it's what the compiler writes");
    assert!(!places.contains_key("slab::f"));
    let place = places["slab::f#2f"][0].as_ref().expect("its id says which");
    assert_eq!(
        (place.name.as_str(), place.line),
        ("rattle/slab/src/b.rt", 8)
    );
}

#[test]
fn what_the_compiler_never_writes_is_refused() {
    let marks = || BTreeMap::from([("slab::f".to_owned(), vec![Some(1)])]);
    let refused = |lines: &str| joined(marks(), lines, &roots()).is_err();
    assert!(refused("slab::f\n/crates/slab/src/a.rt\n"));
    assert!(refused("fn 1f slab::f\n"));
    assert!(refused("fn 1f slab::f\n/crates/slab/src/a.rt\n1\n"));
    assert!(refused("fn 1f slab::f\n/crates/other/src/a.rt\n1 1\n"));
}
