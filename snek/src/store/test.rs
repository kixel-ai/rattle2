use super::*;
use std::sync::Barrier;
use tempfile::TempDir;

fn open(root: &Path) -> Store {
    Store::open(root, SystemTime::now()).unwrap()
}

pub fn kept(root: &Path, texts: &[&str]) -> (Digest, Outputs) {
    let store = open(root);
    let outputs = texts.iter().map(|it| {
        (
            format!("/proofs/{it}"),
            store.add_bytes(it.as_bytes()).unwrap(),
        )
    });
    let outputs: Outputs = outputs.collect();
    let key = Digest::of(texts.concat().as_bytes());
    assert_eq!(store.look(key, Trust::Bytes), Found::Nothing);
    store.keep(key, "a.step", &outputs).unwrap();
    (key, outputs)
}

#[test]
fn another_run_finds_the_same_bytes() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = kept(root.path(), &["one", "", "two"]);
    let store = open(root.path());
    assert_eq!(store.look(key, Trust::Bytes), Found::Whole(outputs.clone()));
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
fn hosted_reuse_checks_versions_but_offline_status_needs_no_tools() {
    let root = TempDir::new().unwrap();
    let store = open(root.path());
    let outputs: Outputs = [("program".to_owned(), store.add_bytes(b"code").unwrap())].into();
    let key = Digest::of(b"build");
    let llvm = |version: &[u8]| Receipt {
        key,
        llvm: Some(Digest::of(version)),
    };
    store.keep(llvm(b"23.1"), "a.build", &outputs).unwrap();
    assert_eq!(
        store.look(llvm(b"23.1"), Trust::Bytes),
        Found::Whole(outputs.clone())
    );
    assert_eq!(store.look(llvm(b"23.2"), Trust::Bytes), Found::Nothing);
    assert_eq!(store.look(key, Trust::Bytes), Found::Nothing);
    assert_eq!(store.look(key, Trust::Stamps), Found::Whole(outputs));
}

/// The native runner looks up a step's own key alone.
#[test]
fn an_isolated_receipt_is_no_receipt_of_the_step() {
    let root = TempDir::new().unwrap();
    let store = open(root.path());
    let outputs: Outputs = [("proofs/a".to_owned(), store.add_bytes(b"a").unwrap())].into();
    let key = Digest::of(b"a step");
    store
        .keep(Store::isolated(key), "a.theorem", &outputs)
        .unwrap();
    assert_eq!(store.look(key, Trust::Bytes), Found::Nothing);
    let own = store.look(Store::isolated(key), Trust::Bytes);
    assert_eq!(own, Found::Whole(outputs));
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
                store.look(key, Trust::Bytes) == Found::Whole(outputs.clone()),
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
    open(root).look(key, Trust::Bytes) == Found::Whole(outputs.clone())
}

#[cfg(unix)]
fn is_seen(root: &Path, key: Digest, outputs: &Outputs) -> bool {
    open(root).look(key, Trust::Stamps) == Found::Whole(outputs.clone())
}

/// Changes one byte in the file's place, as `rattle/test.sh` does, and leaves its size and `mtime`.
#[cfg(unix)]
fn flip(path: &Path, at: usize) {
    use std::io::{Seek, SeekFrom};
    let was = fs::metadata(path).unwrap().modified().unwrap();
    set_mode(path, 0o600).unwrap();
    let mut file = File::options().read(true).write(true).open(path).unwrap();
    let mut byte = [0];
    let seek = |file: &mut File| file.seek(SeekFrom::Start(at as u64)).unwrap();
    seek(&mut file);
    file.read_exact(&mut byte).unwrap();
    seek(&mut file);
    file.write_all(&[byte[0] ^ 0xff]).unwrap();
    file.set_modified(was).unwrap();
}

#[cfg(unix)]
#[test]
fn a_look_by_stamps_sees_all_that_was_written_to() {
    let root = TempDir::new().unwrap();
    let texts = ["what a step wrote", "and more"];
    let (key, outputs) = kept(root.path(), &texts);
    assert!(is_seen(root.path(), key, &outputs));
    let object = |it: &str| {
        let digest = Digest::of(it.as_bytes());
        root.path().join("objects").join(format!("{digest}.zst"))
    };
    let entry = root.path().join("steps").join(key.to_string());
    for path in [&entry, &object(texts[0]), &object(texts[1])] {
        let bytes = fs::read(path).unwrap();
        // A kernel's clock may give a write that comes at once the same time.
        crate::seen::test::settle(path);
        flip(path, bytes.len() / 2);
        assert!(!is_seen(root.path(), key, &outputs), "{}", path.display());
        fs::write(path, &bytes[..bytes.len() - 1]).unwrap();
        assert!(!is_seen(root.path(), key, &outputs), "{}", path.display());
        fs::remove_file(path).unwrap();
        assert!(!is_seen(root.path(), key, &outputs), "{}", path.display());
        fs::write(path, &bytes).unwrap();
        assert!(is_seen(root.path(), key, &outputs), "{}", path.display());
    }
}

/// What the stamps can't see, and that nothing which builds on the bytes goes by them.
#[cfg(unix)]
#[test]
fn a_run_reads_what_a_look_believes() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = kept(root.path(), &["one"]);
    let digest = Digest::of(b"one");
    fs::write(open(root.path()).object(digest), "junk").unwrap();
    let reads: [fn(&Store, Digest, Digest) -> bool; 2] = [
        |store, _, digest| store.file(digest).is_ok(),
        |store, key, _| matches!(store.look(key, Trust::Bytes), Found::Whole(_)),
    ];
    for read in reads {
        let store = open(root.path());
        // As if the disk had lost it, and no time had changed.
        let stamp = Stamp::of(&fs::metadata(store.object(digest)).unwrap());
        store.seen.note(digest, stamp, digest);
        drop(store);
        assert!(is_seen(root.path(), key, &outputs));
        let store = open(root.path());
        assert!(!read(&store, key, digest));
        drop(store);
        // From then on no look believes it either.
        assert!(!is_seen(root.path(), key, &outputs));
    }
}

#[cfg(unix)]
#[test]
fn an_object_that_a_look_read_is_read_once() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = kept(root.path(), &["one"]);
    let digest = Digest::of(b"one");
    let is_noted = || {
        let stamp = Stamp::of(&fs::metadata(open(root.path()).object(digest)).unwrap());
        open(root.path()).seen.get(digest, stamp).is_some()
    };
    assert!(is_noted(), "the run that wrote it noted it");
    // As on a host whose cache an older snek made.
    fs::remove_file(root.path().join("seen")).unwrap();
    assert!(!is_noted());
    crate::seen::test::settle(&open(root.path()).object(digest));
    assert!(is_seen(root.path(), key, &outputs) && is_noted());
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
            assert_eq!(store.look(key, Trust::Bytes), Found::Whole(outputs.clone()));
            let file = store.file(Digest::of(text.as_bytes())).unwrap();
            assert_eq!(fs::read_to_string(file).unwrap(), text);
            assert_eq!(fs::read_to_string(&copy).unwrap(), text);
            // If that is damaged too, the step runs again.
            put(&copy, damaged);
            put(&object, b"junk");
            let store = open(root.path());
            assert!(matches!(store.look(key, Trust::Bytes), Found::Damaged(_)));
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
    assert_eq!(store.look(key, Trust::Bytes), Found::Whole(outputs.clone()));
    let file = store.file(Digest::of(b"one")).unwrap();
    assert_eq!(fs::read(file).unwrap(), b"one");
    fs::remove_file(copy).unwrap();
    // This run has what it checked. The next one has neither, and its step runs again.
    assert_eq!(store.look(key, Trust::Bytes), Found::Whole(outputs.clone()));
    let store = open(root.path());
    assert!(matches!(store.look(key, Trust::Bytes), Found::Damaged(_)));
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
    first.look(key, Trust::Bytes);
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

#[test]
fn of_runs_that_want_the_same_at_once_only_one_unpacks_it() {
    let root = TempDir::new().unwrap();
    let text = "x".repeat(1 << 20);
    kept(root.path(), &[&text]);
    let digest = Digest::of(text.as_bytes());
    let copy = root.path().join(UNPACKED).join(digest.to_string());
    for _ in 0..20 {
        let start = Barrier::new(8);
        let unpacked = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let store = open(root.path());
                    start.wait();
                    let file = store.file(digest).unwrap();
                    assert_eq!(Digest::of(&fs::read(&file).unwrap()), digest);
                    if store.has_grown() {
                        unpacked.fetch_add(1, Ordering::Relaxed);
                    }
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        let inode = |it: &Path| fs::metadata(it).unwrap().ino();
                        assert_eq!(inode(&file), inode(&copy));
                    }
                });
            }
        });
        assert_eq!(unpacked.into_inner(), 1);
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
    let Found::Damaged(why) = open(root.path()).look(two, Trust::Bytes) else {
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
    assert!(matches!(store.look(key, Trust::Bytes), Found::Damaged(_)));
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
                    assert!(matches!(
                        store.look(key, Trust::Bytes),
                        Found::Nothing | Found::Whole(_)
                    ));
                    store.add_bytes(b"a").unwrap();
                    store.keep(key, "a.step", &expected).unwrap();
                    assert_eq!(
                        store.look(key, Trust::Bytes),
                        Found::Whole(expected.clone())
                    );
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
    let dead = runs.join("dead");
    fs::create_dir_all(dead.join("nested")).unwrap();
    fs::write(dead.join("nested/file"), "stale").unwrap();
    set_mode(&dead.join("nested"), 0o555).unwrap();
    set_mode(&dead, 0o555).unwrap();
    fs::write(
        runs.join("legacy.lock"),
        dead.as_os_str().as_encoded_bytes(),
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

#[test]
fn lazy_bytes_are_written_when_something_asks() {
    let root = TempDir::new().unwrap();
    let store = open(root.path());
    let digest = store.add_lazy(b"a source".to_vec());
    assert_eq!(digest, Digest::of(b"a source"));
    let path = store.scratch.path().join(digest.to_string());
    assert!(!path.exists());
    for _ in 0..2 {
        assert_eq!(fs::read(store.file(digest).unwrap()).unwrap(), b"a source");
        // Each crate reads those below it again.
        assert_eq!(store.add_lazy(b"a source".to_vec()), digest);
    }
}

#[cfg(windows)]
#[test]
fn an_open_target_only_counts_if_the_bytes_match() {
    use std::os::windows::fs::OpenOptionsExt;

    let root = TempDir::new().unwrap();
    let store = open(root.path());
    let path = store.entry(Digest::of(b"key"));
    store.seal(&path, "first").unwrap();
    // Permit reads and writes but deny replacement (no FILE_SHARE_DELETE).
    let _reader = File::options()
        .read(true)
        .share_mode(3)
        .open(&path)
        .unwrap();
    store.seal(&path, "first").unwrap();
    assert!(store.seal(&path, "other").is_err());
    assert_eq!(unsealed(&fs::read(path).unwrap()).unwrap(), "first");
}

/// Another thread's child has a copy of each file that is open until it runs its program, which here is `copy`.
#[test]
fn a_held_lock_is_free_once_dropped_whoever_has_a_copy() {
    let root = TempDir::new().unwrap();
    let open = || open_lock(root.path().join("lock")).unwrap();
    let held = Held::take(open()).unwrap().expect("nobody has it");
    let copy = held.file().try_clone().unwrap();
    assert!(Held::take(open()).unwrap().is_none());
    drop(held);
    assert!(Held::take(open()).unwrap().is_some());
    drop(copy);
}

#[test]
fn seed_cache_serves_verified_hits_without_writing_to_seed() {
    let seed = TempDir::new().unwrap();
    let local = TempDir::new().unwrap();
    let (key, outputs) = kept(seed.path(), &["seeded-a", "seeded-b"]);

    // Make the seed store strictly read-only on Unix to prove no locks, stamps, or writes touch it.
    #[cfg(unix)]
    fn set_tree_mode(path: &Path, dir_mode: u32, file_mode: u32) {
        if path.is_dir() {
            for entry in fs::read_dir(path).unwrap() {
                set_tree_mode(&entry.unwrap().path(), dir_mode, file_mode);
            }
            set_mode(path, dir_mode).unwrap();
        } else {
            set_mode(path, file_mode).unwrap();
        }
    }
    #[cfg(unix)]
    set_tree_mode(seed.path(), 0o555, 0o444);

    let store = Store::open_with_seed(
        local.path(),
        Some(seed.path().to_path_buf()),
        SystemTime::now(),
    )
    .unwrap();
    assert_eq!(store.look(key, Trust::Bytes), Found::Whole(outputs.clone()));
    // A hit makes the objects local, so that pruning the seed can't break this run. The receipt goes where the native runner of
    // this run reads it, and nowhere that another run looks.
    assert!(store.used_seed());
    let receipt = store.steps().join(key.to_string());
    assert!(receipt.starts_with(store.scratch()) && receipt.is_file());
    assert!(!local.path().join("steps").join(key.to_string()).exists());
    for digest in outputs.values() {
        assert!(
            local
                .path()
                .join("objects")
                .join(format!("{digest}.zst"))
                .is_file()
        );
    }

    // Delete the entire seed store after lookup to prove local imported copies are self-contained.
    #[cfg(unix)]
    set_tree_mode(seed.path(), 0o755, 0o644);
    fs::remove_dir_all(seed.path()).unwrap();

    for (path, digest) in &outputs {
        assert_eq!(
            format!(
                "/proofs/{}",
                fs::read_to_string(store.file(*digest).unwrap()).unwrap()
            ),
            *path
        );
    }
    // No later run, as one that publishes, finds what only the seed had, and no pass can rest on it.
    let deps = crate::checked::Dependencies {
        steps: [key].into(),
        objects: outputs.values().copied().collect(),
    };
    assert!(store.verify_pass(&deps).is_err());
    let later = open(local.path());
    assert_eq!(later.look(key, Trust::Bytes), Found::Nothing);
    assert!(!later.used_seed());

    // New writes land only in local, never recreating seed.
    let extra_digest = store.add_bytes(b"candidate-only").unwrap();
    let extra_outputs: Outputs = [("/proofs/candidate-only".to_owned(), extra_digest)].into();
    let extra_key = Digest::of(b"candidate-key");
    store
        .keep(extra_key, "candidate.step", &extra_outputs)
        .unwrap();
    assert!(
        local
            .path()
            .join("steps")
            .join(extra_key.to_string())
            .is_file()
    );
    assert!(!seed.path().exists());
}

#[test]
fn damaged_seed_object_is_rejected_and_local_write_replaces_it() {
    let seed = TempDir::new().unwrap();
    let local = TempDir::new().unwrap();
    let (key, outputs) = kept(seed.path(), &["corrupt-me"]);
    let digest = Digest::of(b"corrupt-me");
    fs::write(
        seed.path().join("objects").join(format!("{digest}.zst")),
        b"not valid zstd",
    )
    .unwrap();

    let store = Store::open_with_seed(
        local.path(),
        Some(seed.path().to_path_buf()),
        SystemTime::now(),
    )
    .unwrap();
    assert!(matches!(store.look(key, Trust::Bytes), Found::Damaged(_)));
    assert!(matches!(store.look(key, Trust::Stamps), Found::Damaged(_)));
    assert!(!local.path().join("steps").join(key.to_string()).exists());
    assert!(
        !local
            .path()
            .join("objects")
            .join(format!("{digest}.zst"))
            .exists()
    );
    assert!(store.file(digest).is_err());

    let deps = crate::checked::Dependencies {
        steps: [key].into(),
        objects: [digest].into(),
    };
    assert!(store.verify_pass(&deps).is_err());

    // Local recomputation supersedes the damaged seed without mutating seed.
    store.add_bytes(b"corrupt-me").unwrap();
    store.keep(key, "recomputed.step", &outputs).unwrap();
    assert_eq!(store.look(key, Trust::Bytes), Found::Whole(outputs.clone()));
    assert_eq!(
        fs::read(seed.path().join("objects").join(format!("{digest}.zst"))).unwrap(),
        b"not valid zstd"
    );
}

#[test]
fn a_seeded_run_keeps_only_what_ran() {
    let (seed, local) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (seeded, _) = kept(seed.path(), &["seeded"]);
    let (own, _) = kept(local.path(), &["own"]);
    let store =
        Store::open_with_seed(local.path(), Some(seed.path().into()), SystemTime::now()).unwrap();
    assert!(matches!(store.look(own, Trust::Bytes), Found::Whole(_)));
    assert!(!store.used_seed());
    assert!(matches!(store.look(seeded, Trust::Bytes), Found::Whole(_)));
    // The native runner reads both there, and writes what it ran.
    let ran = Digest::of(b"ran");
    let digest = store.add_bytes(b"what it made").unwrap();
    let outputs: Outputs = [("proofs/a".to_owned(), digest)].into();
    store.pack(ran, &[digest]).unwrap();
    assert!(store.keep_ran(ran).is_err());
    let text = serde_json::to_string(&Entry {
        key: ran,
        llvm: None,
        step: "a.step".to_owned(),
        outputs: outputs.clone(),
    })
    .unwrap();
    store
        .seal(&store.steps().join(ran.to_string()), &text)
        .unwrap();
    store.keep_ran(ran).unwrap();
    for key in [own, seeded, ran] {
        assert!(store.steps().join(key.to_string()).is_file());
    }
    drop(store);
    let store = open(local.path());
    assert!(matches!(store.look(own, Trust::Bytes), Found::Whole(_)));
    assert_eq!(store.look(ran, Trust::Bytes), Found::Whole(outputs));
    assert_eq!(store.look(seeded, Trust::Bytes), Found::Nothing);
}

#[test]
fn a_seed_is_what_its_path_leads_to() {
    let folder = TempDir::new().unwrap();
    let path = |it: &str| folder.path().join(it);
    for it in [
        "root",
        "seed",
        "unsafe-rust-runner/steps",
        "custom-runner/more",
    ] {
        fs::create_dir_all(path(it)).unwrap();
    }
    fs::write(path("file"), "").unwrap();
    let open = |root: &str, seed: &Path| {
        Store::open_with_seed(&path(root), Some(seed.into()), SystemTime::now())
            .map(|it| it.seed.clone())
    };
    let seed = fs::canonicalize(path("seed")).unwrap();
    assert_eq!(open("root", &path("seed")).unwrap(), Some(seed));
    assert_eq!(open("root", &path("root")).unwrap(), None);
    assert_eq!(open("unsafe-rust-runner", &path("seed")).unwrap(), None);
    let mut refused = vec![
        path("gone"),
        path("file"),
        path("unsafe-rust-runner"),
        path("unsafe-rust-runner/"),
        path("unsafe-rust-runner/steps/.."),
        path("custom-runner/more"),
    ];
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        for (to, link) in [
            ("unsafe-rust-runner", "harmless"),
            ("harmless", "twice"),
            ("custom-runner", "other"),
            ("nowhere", "dangling"),
        ] {
            symlink(path(to), path(link)).unwrap();
            refused.push(path(link));
        }
        symlink(path("root"), path("itself")).unwrap();
        assert_eq!(open("root", &path("itself")).unwrap(), None);
    }
    for it in refused {
        let error = open("root", &it).expect_err(&it.display().to_string());
        assert!(
            format!("{error:#}").contains("SNEK_SEED_CACHE"),
            "{error:#}"
        );
    }
}
