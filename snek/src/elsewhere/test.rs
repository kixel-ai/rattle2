use super::*;
use crate::repo::{SOURCES_FILE, output, write};
use std::process::Command;
use tempfile::TempDir;

#[test]
fn a_host_without_rattle_says_which_mir_there_is() {
    let folder = TempDir::new().unwrap();
    let repo = Repo::at(std::fs::canonicalize(folder.path()).unwrap()).unwrap();
    let put = |path: &str, text: &str| write(&repo.root.join(path), text.as_bytes()).unwrap();
    put("snek.toml", "repository = \"o/r\"");
    put("rattle/a/snek.toml", "");
    put("rattle/p/snek.toml", "[rs]\nexports = [\"p::f\"]");
    put("rattle/p/src/main.rt", "fn main() {}");
    let mut git = Command::new("git");
    output(git.args(["init", "-q"]).current_dir(&repo.root)).unwrap();
    let manifest = repo.manifest().unwrap();
    let mirs = Mirs::new(&repo.root.join("cache"), mir::Kind::Mir);
    let folders = ["a", "p"].map(str::to_owned);
    let said = || of_programs(&repo, &manifest, &folders, &mirs).unwrap();
    assert_eq!(said(), ["rattle/p: Git has no MIR of these sources"]);

    let sources = repo.sources().unwrap().of(&manifest, "p").unwrap();
    put(&format!("rattle/p/mir/{SOURCES_FILE}"), &sources);
    let digest = snek::Digest::of(b"mir");
    let beside = [(
        SOURCES_FILE.to_owned(),
        snek::Digest::of(sources.as_bytes()),
    )]
    .into();
    put(
        "rattle/p/mir/program.sha256",
        &mir::hash_file(digest, &beside),
    );
    assert!(
        said()[0].ends_with("which `snek fetch p` gets"),
        "{:?}",
        said()
    );
    mirs.add(b"mir").unwrap();
    assert!(said()[0].ends_with("and so has this host"), "{:?}", said());
}
