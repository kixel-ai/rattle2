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

#[test]
fn a_file_is_ours_or_of_rattles_library() {
    let written = |file: &str| lines::Written {
        file: file.to_owned(),
        statements: vec![Some(3), None],
        ..Default::default()
    };
    let lines = [
        ("slab::f", written("rattle/slab/src/store.rt")),
        ("core::g", written("library/core/src/num.rt")),
    ];
    let lines = Written(lines.map(|it| (it.0.to_owned(), it.1)).into());
    let places = placed(lines, Path::new("/repo"), Path::new("/theirs"));
    let expected = |file: &str, name: &str| {
        let place = Place {
            file: file.into(),
            name: name.to_owned(),
            line: 3,
        };
        vec![Some(place), None]
    };
    let ours = expected("/repo/rattle/slab/src/store.rt", "rattle/slab/src/store.rt");
    assert_eq!(places["slab::f"], ours);
    let theirs = expected("/theirs/library/core/src/num.rt", "library/core/src/num.rt");
    assert_eq!(places["core::g"], theirs);
}
