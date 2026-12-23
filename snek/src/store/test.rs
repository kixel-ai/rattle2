use super::*;
use std::sync::Barrier;
use tempfile::TempDir;

fn kept(root: &Path, texts: &[&str]) -> (Digest, Outputs) {
    let store = Store::open(root).unwrap();
    let outputs = texts.iter().map(|it| {
        (
            format!("/proofs/{it}"),
            store.add_bytes(it.as_bytes()).unwrap(),
        )
    });
    let outputs: Outputs = outputs.collect();
    let key = Digest::of(texts.concat().as_bytes());
    assert_eq!(store.look(key), Found::Nothing);
    store.keep(key, "a.step", &outputs).unwrap();
    (key, outputs)
}

#[test]
fn another_run_finds_the_same_bytes() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = kept(root.path(), &["one", "", "two"]);
    let store = Store::open(root.path()).unwrap();
    assert_eq!(store.look(key), Found::Whole(outputs.clone()));
    for (path, digest) in outputs {
        assert_eq!(
            format!(
                "/proofs/{}",
                fs::read_to_string(store.file(digest).unwrap()).unwrap()
            ),
            path
        );
    }
    assert!(store.file(Digest::of(b"another")).is_err());
}

#[test]
fn no_changed_byte_is_taken() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = kept(root.path(), &["what a step wrote", "and more"]);
    let mut files = vec![root.path().join("steps").join(key.to_string())];
    files.extend(
        outputs
            .values()
            .map(|it| root.path().join("objects").join(format!("{it}.zst"))),
    );
    for (index, path) in files.iter().enumerate() {
        let digest = index
            .checked_sub(1)
            .and_then(|it| outputs.values().nth(it).copied());
        let bytes = fs::read(path).unwrap();
        for at in 0..bytes.len() {
            let mut other = bytes.clone();
            other[at] ^= 1;
            fs::write(path, &other).unwrap();
            // Zstandard ignores some bits, and then the file has the same bytes.
            let store = Store::open(root.path()).unwrap();
            let is_same = digest.is_some_and(|it| {
                store
                    .file(it)
                    .is_ok_and(|path| Digest::of(&fs::read(path).unwrap()) == it)
            });
            assert_eq!(
                store.look(key) == Found::Whole(outputs.clone()),
                is_same,
                "byte {at} of {}",
                path.display()
            );
            fs::write(path, &bytes[..at]).unwrap();
            assert!(
                !is_whole(root.path(), key, &outputs),
                "{at} bytes of {}",
                path.display()
            );
        }
        fs::remove_file(path).unwrap();
        assert!(!is_whole(root.path(), key, &outputs));
        fs::write(path, &bytes).unwrap();
        assert!(is_whole(root.path(), key, &outputs));
    }
}

fn is_whole(root: &Path, key: Digest, outputs: &Outputs) -> bool {
    Store::open(root).unwrap().look(key) == Found::Whole(outputs.clone())
}

#[test]
fn an_entry_of_another_step_is_not_taken() {
    let root = TempDir::new().unwrap();
    let (one, _) = kept(root.path(), &["one"]);
    let (two, _) = kept(root.path(), &["two"]);
    let steps = root.path().join("steps");
    fs::copy(steps.join(one.to_string()), steps.join(two.to_string())).unwrap();
    let Found::Damaged(why) = Store::open(root.path()).unwrap().look(two) else {
        panic!()
    };
    assert_eq!(why, "its entry is another step's");
}

#[test]
fn a_damaged_object_is_replaced() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = kept(root.path(), &["one"]);
    let object = root
        .path()
        .join("objects")
        .join(format!("{}.zst", Digest::of(b"one")));
    fs::write(&object, "junk").unwrap();
    let store = Store::open(root.path()).unwrap();
    assert!(matches!(store.look(key), Found::Damaged(_)));
    store.add_bytes(b"one").unwrap();
    store.keep(key, "a.step", &outputs).unwrap();
    assert!(is_whole(root.path(), key, &outputs));
}

#[test]
fn runs_at_once_do_not_disturb_each_other() {
    let root = TempDir::new().unwrap();
    let start = Barrier::new(8);
    let expected: Outputs = [("/proofs/a".to_owned(), Digest::of(b"a"))].into();
    let key = Digest::of(b"key");
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                start.wait();
                for _ in 0..50 {
                    let store = Store::open(root.path()).unwrap();
                    assert!(matches!(store.look(key), Found::Nothing | Found::Whole(_)));
                    store.add_bytes(b"a").unwrap();
                    store.keep(key, "a.step", &expected).unwrap();
                    assert_eq!(store.look(key), Found::Whole(expected.clone()));
                }
            });
        }
    });
    assert_eq!(fs::read_dir(root.path().join("runs")).unwrap().count(), 0);
}

#[test]
fn only_the_folder_of_a_killed_run_is_swept() {
    let root = TempDir::new().unwrap();
    let alive = Store::open(root.path()).unwrap();
    let digest = alive.add_bytes(b"in use").unwrap();
    let runs = root.path().join("runs");
    fs::create_dir(runs.join("dead")).unwrap();
    fs::write(
        runs.join("dead.lock"),
        runs.join("dead").as_os_str().as_encoded_bytes(),
    )
    .unwrap();
    // One that names another folder deletes nothing there.
    let outside = root.path().join("objects");
    fs::write(
        runs.join("odd.lock"),
        outside.as_os_str().as_encoded_bytes(),
    )
    .unwrap();
    Store::open(root.path()).unwrap();
    assert!(!runs.join("dead").exists() && outside.exists());
    assert_eq!(fs::read(alive.file(digest).unwrap()).unwrap(), b"in use");
}

#[test]
fn a_damaged_root_is_asked_for_again() {
    let root = TempDir::new().unwrap();
    let store = Store::open(root.path()).unwrap();
    let flake = Digest::of(b"flake");
    assert_eq!(store.root(flake), None);
    store.set_root(flake, "/nix/store/root").unwrap();
    assert_eq!(store.root(flake).as_deref(), Some("/nix/store/root"));
    let path = root.path().join("roots").join(flake.to_string());
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace("root", "boot")).unwrap();
    assert_eq!(store.root(flake), None);
}

#[test]
fn no_run_sweeps_one_that_starts() {
    let root = TempDir::new().unwrap();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..300 {
                    let store = Store::open(root.path()).unwrap();
                    store.temporary().unwrap();
                }
            });
        }
    });
}
