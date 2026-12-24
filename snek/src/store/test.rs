use super::*;
use std::sync::Barrier;
use tempfile::TempDir;

fn open(root: &Path) -> Store {
    Store::open(root, SystemTime::now()).unwrap()
}

fn kept(root: &Path, texts: &[&str]) -> (Digest, Outputs) {
    let store = open(root);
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
    let store = open(root.path());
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
    let forget = || fs::remove_dir_all(root.path().join(UNPACKED)).unwrap();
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
            let store = open(root.path());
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
            // The copy that this made has the right bytes, whatever the object has.
            forget();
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
    open(root).look(key) == Found::Whole(outputs.clone())
}

/// Replaces a file, as nobody can write to a copy.
fn put(path: &Path, bytes: &[u8]) {
    let _ = fs::remove_file(path);
    fs::write(path, bytes).unwrap();
}

/// A cache with one entry and the copy of what it names, and the paths of the object and of the copy.
fn unpacked(root: &Path, text: &str) -> (Digest, Outputs, PathBuf, PathBuf) {
    let (key, outputs) = kept(root, &[text]);
    let digest = Digest::of(text.as_bytes());
    let store = open(root);
    store.file(digest).unwrap();
    let (object, copy) = (store.object(digest), store.copy(digest));
    assert!(object.exists() && copy.exists());
    (key, outputs, object, copy)
}

#[test]
fn no_changed_byte_of_a_copy_is_taken() {
    let root = TempDir::new().unwrap();
    let text = "what a step wrote";
    let (key, outputs, object, copy) = unpacked(root.path(), text);
    let packed = fs::read(&object).unwrap();
    for at in 0..text.len() {
        let mut other = text.as_bytes().to_vec();
        other[at] ^= 1;
        for damaged in [&other, &text.as_bytes()[..at]] {
            // With its object, it is made again.
            put(&copy, damaged);
            let store = open(root.path());
            assert_eq!(store.look(key), Found::Whole(outputs.clone()));
            let file = store.file(Digest::of(text.as_bytes())).unwrap();
            assert_eq!(fs::read_to_string(file).unwrap(), text);
            assert_eq!(fs::read_to_string(&copy).unwrap(), text);
            // If that is damaged too, the step runs again.
            put(&copy, damaged);
            put(&object, b"junk");
            let store = open(root.path());
            assert!(matches!(store.look(key), Found::Damaged(_)));
            assert!(store.file(Digest::of(text.as_bytes())).is_err());
            put(&object, &packed);
        }
    }
}

#[test]
fn a_whole_copy_does_for_a_damaged_object() {
    let root = TempDir::new().unwrap();
    let (key, outputs, object, copy) = unpacked(root.path(), "one");
    put(&object, b"junk");
    let store = open(root.path());
    assert_eq!(store.look(key), Found::Whole(outputs.clone()));
    let file = store.file(Digest::of(b"one")).unwrap();
    assert_eq!(fs::read(file).unwrap(), b"one");
    fs::remove_file(copy).unwrap();
    // This run has what it checked. The next one has neither, and its step runs again.
    assert_eq!(store.look(key), Found::Whole(outputs.clone()));
    let store = open(root.path());
    assert!(matches!(store.look(key), Found::Damaged(_)));
    store.add_bytes(b"one").unwrap();
    store.keep(key, "a.step", &outputs).unwrap();
    assert!(is_whole(root.path(), key, &outputs));
}

#[cfg(unix)]
#[test]
fn runs_link_to_one_copy() {
    use std::os::unix::fs::MetadataExt;
    let root = TempDir::new().unwrap();
    let (key, _) = kept(root.path(), &["one"]);
    let digest = Digest::of(b"one");
    let inode = |path: &Path| fs::metadata(path).unwrap().ino();
    let (first, second) = (open(root.path()), open(root.path()));
    let copy = first.copy(digest);
    // Only what needs the file unpacks it.
    first.look(key);
    assert!(!copy.exists() && !first.has_grown());
    let path = first.file(digest).unwrap();
    assert!(first.has_grown());
    assert_eq!(inode(&path), inode(&copy));
    assert_eq!(inode(&second.file(digest).unwrap()), inode(&copy));
    assert!(!second.has_grown());
    assert_eq!(fs::metadata(&copy).unwrap().mode() & 0o777, 0o555);
    drop(first);
    // Whoever replaces the copy after the check changes nothing for the run that made it.
    put(&copy, b"two");
    assert_eq!(fs::read(second.file(digest).unwrap()).unwrap(), b"one");
}

#[cfg(unix)]
#[test]
fn of_runs_that_want_the_same_at_once_only_one_unpacks_it() {
    use std::os::unix::fs::MetadataExt;
    let root = TempDir::new().unwrap();
    let text = "x".repeat(1 << 20);
    kept(root.path(), &[&text]);
    let digest = Digest::of(text.as_bytes());
    let copy = root.path().join(UNPACKED).join(digest.to_string());
    for _ in 0..20 {
        let start = Barrier::new(8);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let store = open(root.path());
                    start.wait();
                    let file = store.file(digest).unwrap();
                    assert_eq!(Digest::of(&fs::read(&file).unwrap()), digest);
                    let inode = |it: &Path| fs::metadata(it).unwrap().ino();
                    assert_eq!(inode(&file), inode(&copy));
                });
            }
        });
        fs::remove_file(&copy).unwrap();
    }
    assert_eq!(fs::read_dir(root.path().join("runs")).unwrap().count(), 0);
}

/// Another process gets the first half of an object, and is killed while it waits for the rest. A Mac can't lock a FIFO, as this has
/// in the object's place.
#[cfg(target_os = "linux")]
#[test]
fn a_run_that_is_killed_as_it_unpacks_leaves_no_copy() {
    use std::process::{Command, Stdio};
    const ROLE: &str = "SNEK_TEST_UNPACKS";
    let digest = Digest::of(b"one");
    if let Some(root) = std::env::var_os(ROLE) {
        open(Path::new(&root)).file(digest).unwrap();
        return;
    }
    let root = TempDir::new().unwrap();
    kept(root.path(), &["one"]);
    let object = root.path().join("objects").join(format!("{digest}.zst"));
    let packed = fs::read(&object).unwrap();
    fs::remove_file(&object).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&object)
            .status()
            .unwrap()
            .success()
    );
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "store::test::a_run_that_is_killed_as_it_unpacks_leaves_no_copy",
        ])
        .env(ROLE, root.path())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    // It opens once the child reads.
    let mut pipe = File::options().write(true).open(&object).unwrap();
    pipe.write_all(&packed[..packed.len() / 2]).unwrap();
    child.kill().unwrap();
    child.wait().unwrap();
    let count = |it: &str| fs::read_dir(root.path().join(it)).unwrap().count();
    assert_eq!((count(UNPACKED), count("runs")), (0, 2));

    put(&object, &packed);
    let store = open(root.path());
    assert_eq!(fs::read(store.file(digest).unwrap()).unwrap(), b"one");
    drop(store);
    assert_eq!((count(UNPACKED), count("runs")), (1, 0));
}

#[test]
fn an_entry_of_another_step_is_not_taken() {
    let root = TempDir::new().unwrap();
    let (one, _) = kept(root.path(), &["one"]);
    let (two, _) = kept(root.path(), &["two"]);
    let steps = root.path().join("steps");
    fs::copy(steps.join(one.to_string()), steps.join(two.to_string())).unwrap();
    let Found::Damaged(why) = open(root.path()).look(two) else {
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
    let store = open(root.path());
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
                    let store = open(root.path());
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
    let alive = open(root.path());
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
    open(root.path());
    assert!(!runs.join("dead").exists() && outside.exists());
    assert_eq!(fs::read(alive.file(digest).unwrap()).unwrap(), b"in use");
}

#[test]
fn a_damaged_root_is_asked_for_again() {
    let root = TempDir::new().unwrap();
    let store = open(root.path());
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
                    let store = open(root.path());
                    store.temporary().unwrap();
                }
            });
        }
    });
}
