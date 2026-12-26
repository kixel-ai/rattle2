use super::*;
use crate::store::{Trust, test::kept};
use snek::Digest;
use snek::session::Found;
use std::time::SystemTime;
use tempfile::TempDir;

fn open(root: &TempDir) -> Store {
    Store::open(root.path(), SystemTime::now()).unwrap()
}

#[test]
fn it_finds_each_kind_of_damage_and_a_look_believes_it() {
    let root = TempDir::new().unwrap();
    let keys: Vec<_> = ["cut", "flipped", "copied", "gone", "whole"]
        .map(|it| kept(root.path(), &[it]).0)
        .into();
    let store = open(&root);
    store.file(Digest::of(b"copied")).unwrap();
    let whole = store.verify().unwrap();
    assert_eq!(
        (whole.entries, whole.objects, whole.copies, whole.damaged),
        (5, 5, 1, Vec::new())
    );
    let object = |it: &str| store.object(Digest::of(it.as_bytes()));
    let cut = root.path().join("steps").join(keys[0].to_string());
    fs::write(&cut, &fs::read(&cut).unwrap()[..70]).unwrap();
    fs::write(object("flipped"), "junk").unwrap();
    let copy = store.copy(Digest::of(b"copied"));
    fs::remove_file(&copy).unwrap();
    fs::write(&copy, "copiex").unwrap();
    fs::remove_file(object("gone")).unwrap();
    // As if the disk had lost it, and no time had changed.
    let digest = Digest::of(b"flipped");
    let stamp = crate::seen::Stamp::of(&fs::metadata(object("flipped")).unwrap());
    store.seen.note(digest, stamp, digest);
    assert!(matches!(
        store.look(keys[1], Trust::Stamps),
        Found::Whole(_)
    ));

    let damaged = store.verify().unwrap().damaged;
    let paths = damaged.iter().map(|it| it.split(':').next().unwrap());
    let shown = |it: &std::path::Path| it.strip_prefix(root.path()).unwrap().display().to_string();
    let mut expected = [&cut, &object("flipped"), &copy, &object("gone")].map(|it| shown(it));
    expected.sort();
    assert_eq!(paths.collect::<Vec<_>>(), expected);
    drop(store);
    let store = open(&root);
    let found = keys.iter().map(|it| store.look(*it, Trust::Stamps));
    let is_whole: Vec<_> = found.map(|it| matches!(it, Found::Whole(_))).collect();
    // The object of the bad copy is good, so its step doesn't run again.
    assert_eq!(is_whole, [false, false, true, false, true]);
}
