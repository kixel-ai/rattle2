use super::*;
use crate::repo::{Repo, output};
use std::collections::BTreeSet;
use std::process::Command;

/// A file that Git doesn't know would make another executable of the same commit.
#[test]
fn the_bundle_is_what_git_has() {
    let root = Repo::find().unwrap().root;
    let folders: BTreeSet<_> = FILES
        .iter()
        .map(|(path, _)| match path.split_once("/src/") {
            Some((folder, _)) => format!("{folder}/src"),
            None => (*path).to_owned(),
        })
        .collect();
    let mut git = Command::new("git");
    git.args(["ls-files", "-co", "--exclude-standard", "--"]);
    let listed = output(git.args(folders).current_dir(&root)).unwrap();
    let names: Vec<_> = FILES.iter().map(|it| it.0).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, listed.lines().collect::<Vec<_>>());
    for (path, bytes) in FILES {
        assert!(fs::read(root.join(path)).unwrap() == *bytes, "{path}");
    }
}

#[test]
fn only_a_crate_that_uses_one_of_snek_brings_it() {
    let own = |text: &str| toml::from_str::<Entry>(text).unwrap();
    let ours = Repo::find().unwrap().manifest().unwrap().root().clone();
    let with = |root: &Root, mut entries: Vec<(String, Entry)>| -> Result<Vec<String>> {
        complete(root, &mut entries)?;
        Ok(entries.into_iter().map(|it| it.0).collect())
    };
    let names = |entries| with(&ours, entries);
    let uses = || ("a".to_owned(), own("deps = [\"record\"]"));
    assert_eq!(names(vec![uses()]).unwrap(), ["a", "rattle/record"]);
    assert_eq!(names(vec![("a".to_owned(), own(""))]).unwrap(), ["a"]);
    let both = vec![("record".to_owned(), own("")), uses()];
    assert_eq!(names(both).unwrap(), ["record", "a"]);
    // One of another repository, which would clash with it.
    let mut pins = ours.clone();
    let pinned = "git = \"https://example.com/a\"\nrev = \"0123456789012345678901234567890123456789\"\npath = \"rattle/record\"";
    let pinned = toml::from_str(pinned).unwrap();
    pins.external.insert("record".to_owned(), pinned);
    assert_eq!(with(&pins, vec![uses()]).unwrap(), ["a"]);
    // The glue of a library, whose runtime uses another. One of that name by somebody else isn't what it was proven with.
    let glue = || {
        (
            "a_c".to_owned(),
            own("deps = [\"ffi_free\", \"ffi_runtime\", \"history\"]"),
        )
    };
    assert_eq!(
        names(vec![glue()]).unwrap(),
        [
            "a_c",
            "rattle/ffi_free",
            "rattle/ffi_runtime",
            "rattle/history",
            "rattle/ffi_parked"
        ]
    );
    let history = || ("history".to_owned(), own(""));
    let said = names(vec![history(), glue()]).unwrap_err().to_string();
    assert!(said.contains("the `history` of snek"), "{said}");
    // A repository with all of them, as ours, uses its own.
    let all = ["ffi_free", "ffi_parked", "ffi_runtime", "history"];
    let mut whole: Vec<_> = all
        .iter()
        .map(|it| ((*it).to_owned(), entry(it).unwrap()))
        .collect();
    whole.iter_mut().for_each(|it| it.1.is_brought = false);
    whole.push(glue());
    assert_eq!(names(whole).unwrap(), [&all[..], &["a_c"]].concat());
    for taken in ["rattle/mirtext", "rattle/interpret/a"] {
        let said = names(vec![(taken.to_owned(), own(""))]).unwrap_err();
        assert!(said.to_string().contains(&format!("`{taken}`")), "{said}");
    }
    assert!(names(vec![("other/interpret".to_owned(), own(""))]).is_ok());
}

/// `snek toolchain` reads this checkout before it proves the runner in it.
#[test]
fn the_bootstrap_is_a_whole_checkout() {
    let folder = tempfile::tempdir().unwrap();
    bootstrap(folder.path()).unwrap();
    let root = std::fs::canonicalize(folder.path()).unwrap();
    let manifest = Repo::at(root).unwrap().manifest().unwrap();
    assert!(manifest.crates().any(|it| it == "rattle/snek_runner"));
}
