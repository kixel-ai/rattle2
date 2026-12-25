//! Every crate here.

use crate::checkout::{chain, crates, entries, files, manifest, root, root_file};
use crate::question::{crate_of, image, is_left_out, listed, sources};
use std::collections::BTreeMap;
use std::fs;

#[test]
fn both_read_each_crate() {
    let (mut foreign, mut of_program) = (0, 0);
    for folder in entries().keys() {
        let said = crate_of(&format!("rattle/{folder}"), &files(folder));
        foreign += usize::from(said.is_foreign);
        of_program += usize::from(!said.of_program.is_empty());
    }
    // There are some of each.
    assert!(foreign > 0 && of_program > 0, "{foreign} {of_program}");
}

#[test]
fn both_leave_out_the_same_programs() {
    let entries = entries();
    let (manifest, crates) = (manifest(&root_file(), &entries), crates(&entries));
    let mut left_out = 0;
    for folder in entries.keys() {
        let chain = chain(&manifest, &crates, folder);
        let has_image = manifest.foreign(folder).is_some();
        // Each program here says what its foreign code is.
        assert!(!is_left_out(&chain, has_image), "{folder}");
        left_out += usize::from(is_left_out(&chain, false));
    }
    assert!(left_out > 0);
}

#[test]
fn both_find_the_files_of_each_image() {
    let manifest = manifest(&root_file(), &entries());
    let mut images = 0;
    for folder in manifest.crates() {
        let Some(it) = manifest.foreign(folder) else {
            continue;
        };
        let paths: Vec<_> = it.sources.iter().chain([&it.image]).cloned().collect();
        let (found, missing) = image(&listed(&paths), &paths);
        assert!(found >= paths.len() && missing == 0, "{folder}");
        images += 1;
    }
    assert!(images > 0);
}

/// `just mir` wrote each `sources.sha256` with what `snek` found.
#[test]
fn both_say_what_each_program_comes_from() {
    let entries = entries();
    let of_programs: BTreeMap<_, _> = crates(&entries)
        .into_iter()
        .map(|it| (it.0, it.1.of_program))
        .collect();
    let listed = listed(&["rattle".to_owned()]);
    let texts = sources(&root_file(), &entries, &listed, &of_programs).expect("a manifest");
    let mut kept = 0;
    for (folder, text) in &texts {
        let path = root().join(format!("rattle/{folder}/mir/sources.sha256"));
        let Ok(written) = fs::read_to_string(&path) else {
            continue;
        };
        assert_eq!(
            written.lines().next(),
            text.lines().next(),
            "settings of {folder}"
        );
        let paths = |it: &str| {
            let lines = it.lines().map(|it| it.split_once("  ").expect("a path").1);
            lines.map(str::to_owned).collect::<Vec<_>>()
        };
        assert_eq!(paths(&written), paths(text), "{folder}");
        kept += 1;
    }
    assert!(kept > 50, "{kept}");
}
