use super::*;
use crate::store::{Store, Trust};
use snek::session::{Found, Outputs};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use tempfile::TempDir;

const NOTHING: Limits = Limits {
    age: Duration::ZERO,
    size: 0,
};

/// A time that only the test moves.
fn day(it: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + it * 86400)
}

fn days(it: u64) -> Limits {
    Limits {
        age: Duration::from_secs(it * 86400),
        size: u64::MAX,
    }
}

fn open(root: &TempDir, at: u64) -> Store {
    Store::open(root.path(), day(at)).unwrap()
}

/// Collects as another run would, whose own folder pins nothing.
fn tidy(root: &TempDir, limits: Limits, at: u64) -> Collected {
    collect(root.path(), limits, day(at), false).unwrap()
}

/// Keeps an entry whose step wrote these.
fn keep(store: &Store, name: &str, texts: &[&str]) -> (Digest, Outputs) {
    let outputs = texts
        .iter()
        .map(|it| (format!("/{it}"), store.add_bytes(it.as_bytes()).unwrap()));
    let (key, outputs) = (Digest::of(name.as_bytes()), outputs.collect());
    store.keep(key, name, &outputs).unwrap();
    (key, outputs)
}

fn object(root: &TempDir, text: &str) -> std::path::PathBuf {
    let digest = Digest::of(text.as_bytes());
    root.path().join("objects").join(format!("{digest}.zst"))
}

fn count(root: &TempDir) -> (usize, usize) {
    let count = |it: &str| fs::read_dir(root.path().join(it)).unwrap().count();
    (count("steps"), count("objects"))
}

fn copies(root: &TempDir) -> usize {
    fs::read_dir(root.path().join(UNPACKED)).unwrap().count()
}

#[test]
fn copies_go_before_entries_when_it_is_too_large() {
    let root = TempDir::new().unwrap();
    let texts = ["1", "22", "333"];
    let (key, outputs) = keep(&open(&root, 0), "a", &texts);
    let packed = tidy(&root, days(99), 0).left;
    // The largest was used last.
    for (at, text) in (1..).zip(texts) {
        let digest = Digest::of(text.as_bytes());
        open(&root, at).file(digest).unwrap();
    }
    let limits = |room| Limits {
        size: packed + room,
        ..days(99)
    };
    let done = tidy(&root, limits(6), 4);
    assert_eq!((done.copies, done.left, copies(&root)), (0, packed + 6, 3));
    let would = collect(root.path(), limits(3), day(4), true).unwrap();
    assert_eq!((would.copies, would.freed, copies(&root)), (2, 3, 3));
    assert_eq!(tidy(&root, limits(3), 4), would);
    assert_eq!((copies(&root), count(&root)), (1, (1, 3)));
    assert_eq!(
        open(&root, 5).look(key, Trust::Bytes),
        Found::Whole(outputs)
    );
}

#[test]
fn a_copy_stays_while_a_run_uses_it() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = keep(&open(&root, 0), "a", &["a"]);
    let digest = outputs["/a"];
    let store = open(&root, 0);
    assert_eq!(store.look(key, Trust::Bytes), Found::Whole(outputs.clone()));
    let file = store.file(digest).unwrap();
    // Another makes something else with the same key, so that only this run's pins keep the copy.
    keep(&open(&root, 0), "a", &["b"]);
    assert_eq!(tidy(&root, NOTHING, 99).copies, 0);
    // Also if someone deleted the object.
    fs::remove_file(object(&root, "a")).unwrap();
    assert_eq!(tidy(&root, NOTHING, 99).copies, 0);
    assert_eq!((copies(&root), fs::read(file).unwrap()), (1, b"a".into()));
    drop(store);
    assert_eq!(tidy(&root, NOTHING, 99).copies, 1);
    assert_eq!(copies(&root), 0);
}

#[test]
fn a_copy_goes_with_its_object() {
    let root = TempDir::new().unwrap();
    let store = open(&root, 0);
    for name in ["a", "b"] {
        let (_, outputs) = keep(&store, name, &[name]);
        store.look(Digest::of(name.as_bytes()), Trust::Bytes);
        drop(outputs);
    }
    drop(store);
    for name in ["a", "b"] {
        let used = open(&root, 0);
        used.file(Digest::of(name.as_bytes())).unwrap();
    }
    assert_eq!(copies(&root), 2);
    // An older snek deletes an entry and its object, and knows of no copies.
    let key = Digest::of(b"a").to_string();
    fs::remove_file(root.path().join("steps").join(key)).unwrap();
    fs::remove_file(object(&root, "a")).unwrap();
    let done = tidy(&root, days(30), 0);
    assert_eq!((done.entries, done.objects, done.copies), (0, 0, 1));
    // And this one deletes both, however much room there is.
    let done = tidy(&root, days(30), 31);
    assert_eq!((done.entries, done.objects, done.copies), (1, 1, 1));
    assert_eq!((copies(&root), done.left), (0, 0));
}

#[test]
fn a_cache_of_an_older_snek_has_no_copies() {
    let root = TempDir::new().unwrap();
    keep(&open(&root, 0), "a", &["a"]);
    fs::remove_dir(root.path().join(UNPACKED)).unwrap();
    assert_eq!(tidy(&root, NOTHING, 1).entries, 1);
}

#[test]
fn what_no_checkout_uses_goes_and_can_be_built_again() {
    let root = TempDir::new().unwrap();
    let ((old, old_outputs), (used, used_outputs)) = {
        let one = open(&root, 0);
        (
            keep(&one, "old", &["shared", "only old"]),
            keep(&one, "used", &["shared", "only used"]),
        )
    };
    // Another checkout uses one of them later, and one that was new then stays too.
    assert_eq!(
        open(&root, 20).look(used, Trust::Bytes),
        Found::Whole(used_outputs.clone())
    );
    keep(&open(&root, 15), "new", &["new"]);
    assert_eq!(tidy(&root, days(30), 30).entries, 0);
    let done = tidy(&root, days(30), 31);
    assert_eq!((done.entries, done.objects), (1, 1));
    assert!(object(&root, "shared").exists() && !object(&root, "only old").exists());

    // It is a plain miss, not damage, and the step's new outputs are kept as the first were.
    let store = open(&root, 31);
    assert_eq!(store.look(old, Trust::Bytes), Found::Nothing);
    assert_eq!(store.look(used, Trust::Bytes), Found::Whole(used_outputs));
    assert_eq!(keep(&store, "old", &["shared", "only old"]).1, old_outputs);
    drop(store);
    assert_eq!(
        open(&root, 31).look(old, Trust::Bytes),
        Found::Whole(old_outputs)
    );
}

#[test]
fn what_was_used_longest_ago_goes_first_when_it_is_too_large() {
    let root = TempDir::new().unwrap();
    for (at, name) in ["a", "b", "c"].into_iter().enumerate() {
        keep(&open(&root, at as u64), name, &[name]);
    }
    let a = Digest::of(b"a");
    assert!(matches!(
        open(&root, 5).look(a, Trust::Bytes),
        Found::Whole(_)
    ));
    let all = collect(root.path(), days(99), day(6), true).unwrap();
    assert_eq!((all.entries, all.freed), (0, 0));
    let limits = Limits {
        size: all.left - 1,
        ..days(99)
    };
    let done = tidy(&root, limits, 6);
    assert_eq!((done.entries, done.objects), (1, 1));
    assert_eq!(done.freed + done.left, all.left);
    assert!(object(&root, "a").exists() && !object(&root, "b").exists());
}

#[test]
fn collection_respects_the_lease_until_drop() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = keep(&open(&root, 0), "step", &["one"]);
    let run = open(&root, 1);
    let scratch = run.scratch().to_owned();
    let lease = scratch.with_extension("lock");
    assert!(lease.exists());
    assert_eq!(run.look(key, Trust::Bytes), Found::Whole(outputs.clone()));
    let digest = outputs["/one"];
    let path = run.file(digest).unwrap();
    let lock = root.path().join(UNPACKING).join(digest.to_string());
    let done = std::thread::scope(|scope| scope.spawn(|| tidy(&root, NOTHING, 2)).join().unwrap());
    assert_eq!((done.entries, done.objects, done.copies), (0, 0, 0));
    assert!(lock.exists());
    assert_eq!(fs::read(path).unwrap(), b"one");
    drop(run);
    assert!(!lease.exists() && !scratch.exists());
    let next = open(&root, 3);
    let done = tidy(&root, NOTHING, 3);
    assert_eq!((done.entries, done.objects, done.copies), (1, 1, 1));
    assert!(!lock.exists());
    assert_eq!(next.look(key, Trust::Bytes), Found::Nothing);
}

#[test]
fn a_live_run_keeps_what_it_looked_up_and_what_it_made() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = keep(&open(&root, 0), "looked up", &["one", "two"]);
    let reader = open(&root, 1);
    assert_eq!(
        reader.look(key, Trust::Bytes),
        Found::Whole(outputs.clone())
    );
    let writer = open(&root, 1);
    let (made, _) = keep(&writer, "made", &["three"]);
    // Another run makes something else with the same key, so no entry names what the reader found, and only its pins
    // keep that.
    let other = open(&root, 1);
    keep(&other, "looked up", &["four"]);
    drop(other);

    let done = tidy(&root, NOTHING, 99);
    assert_eq!((done.entries, done.objects), (0, 0));
    for (path, digest) in outputs {
        let text = fs::read_to_string(reader.file(digest).unwrap()).unwrap();
        assert_eq!(format!("/{text}"), path);
    }
    drop(reader);
    assert!(matches!(writer.look(made, Trust::Bytes), Found::Whole(_)));
    assert_eq!(tidy(&root, NOTHING, 99).entries, 1);
    drop(writer);
    tidy(&root, NOTHING, 99);
    assert_eq!(count(&root), (0, 0));
}

#[test]
fn a_run_pins_before_it_writes() {
    let root = TempDir::new().unwrap();
    let store = open(&root, 0);
    let one = store.add_bytes(b"one").unwrap();
    // It stops after the first, as one does that a collection comes between.
    let outputs = [
        ("/1".to_owned(), one),
        ("/2".to_owned(), Digest::of(b"lost")),
    ];
    store
        .keep(Digest::of(b"key"), "a.step", &outputs.into())
        .unwrap_err();
    assert_eq!(count(&root), (0, 1));
    assert_eq!(tidy(&root, NOTHING, 99).objects, 0);
    drop(store);
    assert_eq!(tidy(&root, days(99), 0).objects, 1);
}

#[test]
fn nothing_is_pinned_while_a_collection_goes_on() {
    let root = TempDir::new().unwrap();
    let (key, outputs) = keep(&open(&root, 0), "a", &["a"]);
    let store = open(&root, 0);
    let digest = store.add_bytes(b"a").unwrap();
    assert_eq!(outputs["/a"], digest);
    let uses: [&(dyn Fn() + Sync); 2] = [&|| drop(store.look(key, Trust::Bytes)), &|| {
        store.keep(key, "a", &outputs).unwrap();
    }];
    for used in uses {
        let collection = gate(root.path()).unwrap();
        collection.lock().unwrap();
        std::thread::scope(|scope| {
            let (sender, done) = mpsc::channel();
            scope.spawn(move || {
                used();
                sender.send(()).unwrap();
            });
            // It can't end before the lock is free, however slow this host is.
            let early = done.recv_timeout(Duration::from_millis(200));
            assert_eq!(early, Err(mpsc::RecvTimeoutError::Timeout));
            drop(collection);
            done.recv().unwrap();
        });
    }
}

#[test]
fn a_collection_waits_for_who_pins() {
    let root = TempDir::new().unwrap();
    keep(&open(&root, 0), "a", &["a"]);
    let pinning = gate(root.path()).unwrap();
    pinning.lock_shared().unwrap();
    std::thread::scope(|scope| {
        let (sender, done) = mpsc::channel();
        let root = &root;
        scope.spawn(move || sender.send(tidy(root, NOTHING, 1)).unwrap());
        assert!(done.recv_timeout(Duration::from_millis(200)).is_err());
        assert_eq!(count(root), (1, 1));
        drop(pinning);
        assert_eq!(done.recv().unwrap().entries, 1);
    });
}

#[test]
fn runs_and_collections_at_once_never_lose_what_is_used() {
    let root = TempDir::new().unwrap();
    let is_over = AtomicBool::new(false);
    let (hits, misses) = (AtomicBool::new(false), AtomicBool::new(false));
    // Makes sure that there is something to collect.
    open(&root, 0);
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                while !is_over.load(Ordering::Relaxed) {
                    tidy(&root, NOTHING, 1);
                }
            });
        }
        let runs: Vec<_> = (0..4)
            .map(|lane| {
                let (root, hits, misses) = (&root, &hits, &misses);
                scope.spawn(move || {
                    for round in 0..200 {
                        let store = open(root, 0);
                        for at in 0..4 {
                            // The lanes share steps, and all steps share an object.
                            let name = format!("{}", (lane + round + at) % 5);
                            let key = Digest::of(name.as_bytes());
                            match store.look(key, Trust::Bytes) {
                                Found::Whole(outputs) => {
                                    hits.store(true, Ordering::Relaxed);
                                    for (path, digest) in outputs {
                                        let file = store.file(digest).unwrap();
                                        assert_eq!(
                                            format!("/{}", fs::read_to_string(file).unwrap()),
                                            path
                                        );
                                    }
                                }
                                Found::Nothing => {
                                    misses.store(true, Ordering::Relaxed);
                                    let (key, outputs) = keep(&store, &name, &["shared", &name]);
                                    assert_eq!(
                                        store.look(key, Trust::Bytes),
                                        Found::Whole(outputs)
                                    );
                                }
                                found => panic!("{found:?}"),
                            }
                        }
                    }
                })
            })
            .collect();
        let ended: Vec<_> = runs.into_iter().map(|it| it.join()).collect();
        is_over.store(true, Ordering::Relaxed);
        assert!(ended.iter().all(Result::is_ok));
    });
    assert!(hits.into_inner() && misses.into_inner());
    tidy(&root, NOTHING, 1);
    assert_eq!((count(&root), copies(&root)), ((0, 0), 0));
}

/// Another process pins an entry until it is killed, which leaves its lock and its pins behind.
#[test]
fn a_killed_run_pins_nothing() {
    const ROLE: &str = "SNEK_TEST_ROOT";
    let key = Digest::of(b"a");
    if let Some(root) = std::env::var_os(ROLE) {
        let store = Store::open(Path::new(&root), day(0)).unwrap();
        assert!(matches!(store.look(key, Trust::Bytes), Found::Whole(_)));
        std::io::stderr().write_all(b"!").unwrap();
        // Until it is killed.
        std::io::stdin().read_to_end(&mut Vec::new()).unwrap();
        return;
    }
    let root = TempDir::new().unwrap();
    keep(&open(&root, 0), "a", &["a"]);
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "--nocapture",
            "store::collect::test::a_killed_run_pins_nothing",
        ])
        .env(ROLE, root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stderr.as_mut().unwrap().read_exact(&mut [0]).unwrap();
    let alive = collect(root.path(), NOTHING, day(99), false);
    // `wait` closes it otherwise, and on macOS the child can then still end by itself, which deletes its folder.
    let stdin = child.stdin.take();
    child.kill().unwrap();
    child.wait().unwrap();
    drop(stdin);
    assert_eq!(alive.unwrap().entries, 0);
    assert_eq!(count(&root), (1, 1));
    assert_eq!(fs::read_dir(root.path().join("runs")).unwrap().count(), 2);

    assert_eq!(tidy(&root, NOTHING, 99).entries, 1);
    assert_eq!(count(&root), (0, 0));
    assert_eq!(fs::read_dir(root.path().join("runs")).unwrap().count(), 0);
}

#[test]
fn what_an_interrupted_collection_left_goes_the_next_time() {
    let root = TempDir::new().unwrap();
    let store = open(&root, 0);
    let (one, _) = keep(&store, "one", &["shared", "one"]);
    let (two, outputs) = keep(&store, "two", &["shared", "two"]);
    drop(store);
    // It deletes entries first.
    fs::remove_file(root.path().join("steps").join(one.to_string())).unwrap();
    assert_eq!(
        open(&root, 0).look(two, Trust::Bytes),
        Found::Whole(outputs)
    );
    let done = tidy(&root, days(99), 0);
    assert_eq!((done.entries, done.objects), (0, 1));
    assert!(object(&root, "shared").exists() && !object(&root, "one").exists());
}

/// Makes the deletion of an object fail, and looks at what is left.
#[test]
fn a_collection_that_stops_leaves_no_entry_without_its_objects() {
    let root = TempDir::new().unwrap();
    let (key, _) = keep(&open(&root, 0), "a", &["a"]);
    let stuck = object(&root, "a");
    fs::remove_file(&stuck).unwrap();
    fs::create_dir(&stuck).unwrap();
    collect(root.path(), NOTHING, day(1), false).unwrap_err();
    assert_eq!(open(&root, 1).look(key, Trust::Bytes), Found::Nothing);
}

#[test]
fn it_deletes_nothing_if_it_cannot_tell_what_a_run_uses() {
    let root = TempDir::new().unwrap();
    keep(&open(&root, 0), "a", &["a"]);
    // One of an older snek has no pins.
    let folder = root.path().join("runs/older");
    fs::create_dir(&folder).unwrap();
    let run = fs::File::create_new(folder.with_extension("lock")).unwrap();
    run.lock().unwrap();
    let pins = folder.join(PINS);
    let error = |root: &TempDir| {
        let error = collect(root.path(), NOTHING, day(1), false).unwrap_err();
        assert_eq!(count(root), (1, 1));
        format!("{error:#}")
    };
    assert!(error(&root).contains("older snek"));
    fs::write(&pins, "0123").unwrap();
    assert!(error(&root).contains("cut off"));
    // Closing it isn't enough: a process that another test starts has a copy until it runs its program.
    run.unlock().unwrap();
    assert_eq!(tidy(&root, NOTHING, 1).entries, 1);
}

#[test]
fn it_only_deletes_what_is_from_snek() {
    let root = TempDir::new().unwrap();
    let store = open(&root, 0);
    keep(&store, "a", &["a"]);
    let flake = Digest::of(b"flake");
    store.set_root(flake, "/nix/store/root").unwrap();
    drop(store);
    let ours = ["steps/notes", "objects/notes.zst", "roots/notes"].map(|it| root.path().join(it));
    for path in &ours {
        fs::write(path, "ours").unwrap();
    }
    // Using a root keeps it.
    assert!(open(&root, 5).root(flake).is_some());
    tidy(&root, days(3), 8);
    assert!(open(&root, 5).root(flake).is_some());
    let would = collect(root.path(), days(3), day(9), true).unwrap();
    assert_eq!(count(&root), (1, 1));
    assert_eq!(would.entries, 0, "the last one collected it already");
    tidy(&root, days(3), 9);
    assert_eq!(open(&root, 9).root(flake), None);
    assert!(ours.iter().all(|it| it.exists()));
}

// Only Linux installs the native runner. Backdating its directory this way requires Unix.
#[cfg(unix)]
#[test]
fn native_tools_expire_by_age_unless_pinned() {
    let root = TempDir::new().unwrap();
    let store = open(&root, 0);
    let key = Digest::of(b"runner");
    let runner = store.runner(key).unwrap();
    let lock = runner.with_extension("lock");
    let orphan = runner.with_file_name(format!("{}.lock", Digest::of(b"failed")));
    let status = root.path().join("status").join(key.to_string());
    fs::create_dir_all(&runner).unwrap();
    fs::write(runner.join("snek_runner"), "program").unwrap();
    fs::create_dir(root.path().join("status")).unwrap();
    for path in [&lock, &orphan, &status] {
        fs::File::create(path)
            .unwrap()
            .set_modified(day(0))
            .unwrap();
    }
    fs::File::open(&runner)
        .unwrap()
        .set_modified(day(0))
        .unwrap();
    let limits = Limits { size: 0, ..days(3) };
    tidy(&root, limits, 3);
    assert!(status.exists() && orphan.exists());
    let dry = collect(root.path(), limits, day(4), true).unwrap();
    assert_eq!(dry.copies, 2);
    assert!(status.exists() && orphan.exists());
    assert_eq!(tidy(&root, limits, 4), dry);
    assert!(!status.exists() && !orphan.exists());
    assert!(runner.exists() && lock.exists());
    drop(store);
    let dry = collect(root.path(), limits, day(4), true).unwrap();
    assert_eq!((dry.copies, dry.freed), (2, 7));
    assert_eq!(tidy(&root, limits, 4), dry);
    assert!(!runner.exists() && !lock.exists());
}

#[test]
fn a_dry_run_says_the_same_and_deletes_nothing() {
    let root = TempDir::new().unwrap();
    assert_eq!(
        collect(&root.path().join("none"), NOTHING, day(0), false)
            .unwrap()
            .left,
        0
    );
    let (key, outputs) = keep(&open(&root, 0), "a", &["a", "b"]);
    let would = collect(root.path(), NOTHING, day(1), true).unwrap();
    assert_eq!(
        open(&root, 0).look(key, Trust::Bytes),
        Found::Whole(outputs)
    );
    assert_eq!((would.entries, would.objects, would.left), (1, 2, 0));
    assert_eq!(tidy(&root, NOTHING, 1), would);
}

#[test]
fn a_damaged_entry_holds_no_object() {
    let root = TempDir::new().unwrap();
    let (key, _) = keep(&open(&root, 0), "a", &["a"]);
    let path = root.path().join("steps").join(key.to_string());
    fs::write(&path, "junk").unwrap();
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(day(0))
        .unwrap();
    let done = tidy(&root, days(1), 1);
    assert_eq!((done.entries, done.objects), (0, 1));
    assert!(matches!(
        open(&root, 1).look(key, Trust::Bytes),
        Found::Damaged(_)
    ));
    assert_eq!(tidy(&root, days(1), 2).entries, 1);
}

/// Compares what goes with the plain rules, for caches of any shape.
#[test]
fn what_goes_follows_the_rules() {
    let mut state = 1_u64;
    let mut below = |end: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % end
    };
    let digest = |kind: &str, it: u64| Digest::of(format!("{kind}{it}").as_bytes());
    let (mut evicted, mut over, mut spared) = (0, 0, 0);
    for _ in 0..5000 {
        let objects: BTreeMap<_, _> = (0..below(8))
            .map(|it| (digest("object", it), below(50)))
            .collect();
        let entries: Vec<_> = (0..below(8))
            .map(|it| Used {
                key: digest("entry", it),
                at: day(below(12)),
                size: below(5),
                // Some name an object that is gone.
                objects: (0..9)
                    .filter(|_| below(4) == 0)
                    .map(|it| digest("object", it))
                    .collect(),
            })
            .collect();
        let mut copies: BTreeMap<_, _> = (0..9)
            .map(|it| (digest("object", it), (day(below(12)), below(100))))
            .collect();
        copies.retain(|_, _| below(2) == 0);
        let mut pins = BTreeSet::new();
        for entry in &entries {
            if below(5) == 0 {
                pins.insert(entry.key);
                pins.extend(&entry.objects);
            }
        }
        if below(3) == 0 {
            pins.insert(digest("object", below(9)));
        }
        let limits = Limits {
            age: Duration::from_secs(below(12) * 86400),
            size: below(300),
        };
        let now = day(8);
        let held = Held {
            entries: entries.clone(),
            objects: objects.clone(),
            copies: copies.clone(),
        };
        let (gone, collected) = choose(held, &pins, limits, now);
        let lengths = [gone.entries.len(), gone.objects.len(), gone.copies.len()];
        assert_eq!(
            [collected.entries, collected.objects, collected.copies],
            lengths
        );
        let sets = [gone.entries, gone.objects, gone.copies].map(BTreeSet::from_iter);
        assert_eq!(
            sets.each_ref().map(BTreeSet::len),
            lengths,
            "one went twice"
        );
        let [old, unnamed, unpacked] = sets;

        // An object goes exactly if nothing that stays names it.
        let is_named = |object: &Digest, gone: &BTreeSet<Digest>| {
            let mut stay = entries.iter().filter(|it| !gone.contains(&it.key));
            pins.contains(object) || stay.any(|it| it.objects.contains(object))
        };
        for object in objects.keys() {
            assert_eq!(unnamed.contains(object), !is_named(object, &old));
        }
        // A copy goes at least if its object isn't there or goes, unless a run pins it.
        let alone = |gone: &BTreeSet<Digest>| -> BTreeSet<Digest> {
            let has_object = |it: &Digest| objects.contains_key(it) && is_named(it, gone);
            let alone = |it: &&Digest| !pins.contains(*it) && !has_object(it);
            copies.keys().filter(alone).copied().collect()
        };
        let left = |gone: &BTreeSet<Digest>, unpacked: &BTreeSet<Digest>| -> u64 {
            let stay = entries.iter().filter(|it| !gone.contains(&it.key));
            let named = objects.iter().filter(|it| is_named(it.0, gone));
            let whole = copies.iter().filter(|it| !unpacked.contains(it.0));
            stay.map(|it| it.size).sum::<u64>()
                + named.map(|it| *it.1).sum::<u64>()
                + whole.map(|it| it.1.1).sum::<u64>()
        };
        assert_eq!(collected.left, left(&old, &unpacked));
        let none = BTreeSet::new();
        let unnamed_too: u64 = objects
            .iter()
            .filter(|it| !is_named(it.0, &none))
            .map(|it| *it.1)
            .sum();
        assert_eq!(
            collected.freed,
            left(&none, &none) + unnamed_too - collected.left
        );

        // Those that are old go. Others only while the rest is too large: first the copies and then the entries, from the
        // one that was used longest ago.
        let mut expected: BTreeSet<_> = entries
            .iter()
            .filter(|it| !pins.contains(&it.key) && now > it.at + limits.age)
            .map(|it| it.key)
            .collect();
        let mut expected_copies = alone(&expected);
        let mut by_use: Vec<_> = copies.iter().map(|(it, (at, _))| (*at, *it)).collect();
        by_use.sort();
        for (_, copy) in by_use {
            if !pins.contains(&copy) && left(&expected, &expected_copies) > limits.size {
                expected_copies.insert(copy);
            }
        }
        spared += usize::from(old == expected && unpacked.len() > alone(&expected).len());
        let mut by_use: Vec<_> = entries.iter().map(|it| (it.at, it.key)).collect();
        by_use.sort();
        for (_, key) in by_use {
            if !pins.contains(&key) && left(&expected, &expected_copies) > limits.size {
                evicted += usize::from(expected.insert(key));
                expected_copies.extend(alone(&expected));
            }
        }
        assert_eq!((&old, &unpacked), (&expected, &expected_copies));
        over += usize::from(collected.left > limits.size);
    }
    assert!(spared > 100, "{spared}");
    assert!(evicted > 100 && over > 100, "{evicted} {over}");
}

#[test]
fn mir_and_lines_that_nothing_needed_for_long_go() {
    for kind in Kind::ALL {
        let root = TempDir::new().unwrap();
        drop(open(&root, 0));
        let mirs = crate::mir::Mirs::new(root.path(), kind);
        let [old, used] = [b"old", b"new"].map(|it| mirs.path(mirs.add(it).unwrap()));
        for path in [&old, &used] {
            let file = fs::File::options().write(true).open(path).unwrap();
            file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
        }
        // Whoever proves or fetches it again uses it.
        mirs.add(b"new").unwrap();
        collect(root.path(), days(30), SystemTime::now(), false).unwrap();
        assert_eq!((old.exists(), used.exists()), (false, true));
    }
}

/// What `snek release` keeps obeys both limits, whether or not a run ever opened the cache.
#[test]
fn releases_go_by_age_and_then_by_size() {
    for has_runs in [false, true] {
        let root = TempDir::new().unwrap();
        if has_runs {
            drop(open(&root, 0));
        }
        let kept = || {
            let mut names = Vec::new();
            for folder in RELEASES {
                for file in fs::read_dir(root.path().join(folder)).unwrap() {
                    names.push(file.unwrap().file_name().into_string().unwrap());
                }
            }
            names.retain(|name| name != "stray");
            names.sort();
            names
        };
        // The folders share the limit, and the order of their names says nothing.
        let files = [
            (RELEASES[0], "d.json", 1),
            (RELEASES[1], "c.crate", 2),
            (RELEASES[0], "b.json", 3),
            (RELEASES[1], "a.crate", 4),
        ];
        for (folder, name, at) in files {
            fs::create_dir_all(root.path().join(folder)).unwrap();
            let path = root.path().join(folder).join(name);
            fs::write(&path, [0; 10]).unwrap();
            let file = fs::File::options().append(true).open(path).unwrap();
            file.set_modified(day(at)).unwrap();
        }
        // It wrote no folder there, which counts for nothing and stops nothing.
        for folder in RELEASES {
            fs::create_dir(root.path().join(folder).join("stray")).unwrap();
        }
        let limits = |age, size| Limits { size, ..days(age) };
        assert_eq!(tidy(&root, limits(9, 40), 5).copies, 0);
        let would = collect(root.path(), limits(3, 40), day(5), true).unwrap();
        assert_eq!((would.copies, would.freed, would.left), (1, 10, 30));
        assert_eq!(kept().len(), 4);
        assert_eq!(tidy(&root, limits(3, 40), 5), would);
        assert_eq!(kept(), ["a.crate", "b.json", "c.crate"]);
        let done = tidy(&root, limits(9, 19), 5);
        assert_eq!((done.copies, done.freed, done.left), (2, 20, 10));
        assert_eq!(kept(), ["a.crate"]);
        assert_eq!(tidy(&root, limits(9, 0), 5).left, 0);
    }
}

#[test]
fn automatic_cleanup_is_shared_but_prune_is_immediate() {
    let root = TempDir::new().unwrap();
    let now = day(1);
    let write = |name, at| {
        let run = open(&root, 0);
        keep(&run, name, &[name]);
        run.tidy(NOTHING, at).unwrap();
    };
    keep(&open(&root, 0), "before", &["before"]);
    write("first", now);
    assert_eq!(count(&root), (1, 1));
    write("second", now + Duration::from_secs(3599));
    assert_eq!(count(&root), (2, 2));
    assert_eq!(tidy(&root, NOTHING, 1).entries, 2);
    write("third", now);
    write("fourth", now + Duration::from_secs(3600));
    assert_eq!(count(&root), (1, 1));
    // A competitor skips even if the winner hasn't written the stamp yet.
    throttled(root.path(), NOTHING, day(2), || {
        throttled(root.path(), NOTHING, day(2), || -> Result<()> {
            panic!("two concurrent scans")
        })
    })
    .unwrap();
}

#[test]
fn pins_and_replacements_after_the_scan_win() {
    let root = TempDir::new().unwrap();
    let (read, _) = keep(&open(&root, 0), "read", &["reader"]);
    let (write, _) = keep(&open(&root, 0), "write", &["writer"]);
    let (renewed, _) = keep(&open(&root, 0), "renewed", &["newer"]);
    keep(&open(&root, 0), "unused", &["old"]);
    let run = open(&root, 0);
    // A scan can finish even with another holder of opening. Pins taken before
    // the removal phase count, regardless of when the candidates were found.
    let shared = gate(root.path()).unwrap();
    shared.lock_shared().unwrap();
    let scan = std::thread::scope(|scope| {
        let scan = scope.spawn(|| Scan::read(root.path(), NOTHING, day(3)).unwrap());
        assert!(run.find(read).unwrap().is_some());
        let object = run.add_bytes(b"writer").unwrap();
        run.pack(write, &[object]).unwrap();
        scan.join().unwrap()
    });
    drop(shared);
    // This run finishes before collection takes the gate.
    assert!(open(&root, 1).find(renewed).unwrap().is_some());
    let done = scan.finish(root.path(), NOTHING, day(3), false).unwrap();
    assert_eq!(done.entries, 1);
    for key in [read, write, renewed] {
        assert!(matches!(run.look(key, Trust::Bytes), Found::Whole(_)));
    }
}

#[test]
fn a_writer_that_ended_during_collection_can_name_an_old_object() {
    let root = TempDir::new().unwrap();
    let (old, _) = keep(&open(&root, 0), "old", &["shared"]);
    let writer = open(&root, 0);
    let key = Digest::of(b"new");
    let object = writer.add_bytes(b"shared").unwrap();
    writer.pack(key, &[object]).unwrap();
    let scan = Scan::read(root.path(), NOTHING, day(2)).unwrap();
    // The native runner publishes its own receipt after Store::pack.
    let entry = Entry {
        key,
        llvm: None,
        step: "new".into(),
        outputs: [("out".into(), object)].into(),
    };
    writer
        .seal(&writer.entry(key), &serde_json::to_string(&entry).unwrap())
        .unwrap();
    drop(writer);
    scan.finish(root.path(), NOTHING, day(2), false).unwrap();
    let store = open(&root, 2);
    assert_eq!(store.look(old, Trust::Bytes), Found::Nothing);
    assert!(matches!(store.look(key, Trust::Bytes), Found::Whole(_)));
}

#[cfg(unix)]
#[test]
fn only_old_unpinned_toolchains_and_idle_remote_trees_expire() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = TempDir::new().unwrap();
    let rattle = root.path().join("rattle");
    let pinned = open(&root, 0);
    let commit = |letter: &str| rattle.join(letter.repeat(40));
    let [old, recent, active, legacy] = ["a", "b", "c", "d"].map(commit);
    let remote = rattle.join("remote/host.name-123");
    let roots = rattle.join("roots");
    fs::create_dir_all(&roots).unwrap();
    fs::write(roots.join("keep"), b"still here").unwrap();
    for dir in [&old, &recent, &active, &legacy, &remote] {
        fs::create_dir_all(dir.join("lib")).unwrap();
        fs::write(dir.join("lib/file"), b"12345").unwrap();
    }
    let link = commit("e");
    symlink(&roots, &link).unwrap();
    symlink(&roots, old.join("lib/link")).unwrap();
    pinned.toolchain(&"c".repeat(40)).unwrap();
    for (dir, at) in [(&recent, 3), (&old, 0), (&active, 0), (&link, 0)] {
        fs::File::create(dir.with_extension("used"))
            .unwrap()
            .set_modified(day(at))
            .unwrap();
    }
    for dir in [old.join("lib"), old.clone()] {
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    }
    let lock = fs::File::create(remote.with_added_extension("lock")).unwrap();
    lock.set_modified(day(0)).unwrap();
    lock.lock().unwrap();
    fs::File::open(&remote)
        .unwrap()
        .set_modified(day(0))
        .unwrap();
    let dry = collect(root.path(), days(3), day(4), true).unwrap();
    assert!(!legacy.with_extension("used").exists() && old.exists());
    assert_eq!(dry.freed, 5 + roots.as_os_str().len() as u64);
    assert_eq!(tidy(&root, days(3), 4), dry);
    assert!(!old.exists() && !old.with_extension("used").exists());
    assert!(legacy.with_extension("used").exists());
    assert!(recent.exists() && active.exists() && link.is_symlink() && remote.exists());
    assert!(roots.join("keep").exists());
    lock.unlock().unwrap();
    lock.set_modified(day(4)).unwrap();
    assert_eq!(tidy(&root, days(3), 4).freed, 0);
    lock.set_modified(day(0)).unwrap();
    let dry = collect(root.path(), days(3), day(4), true).unwrap();
    assert_eq!(dry.freed, 5);
    assert_eq!(tidy(&root, days(3), 4), dry);
    assert!(!remote.exists());
    drop(pinned);
    assert_eq!(tidy(&root, days(3), 4).freed, 5);
    assert!(!active.exists());
    assert!(recent.exists() && legacy.exists());
    assert_eq!(tidy(&root, days(3), 8).freed, 10);
}

#[cfg(unix)]
#[test]
fn borrowed_toolchains_and_remote_directories_are_untouched() {
    use std::os::unix::fs::symlink;
    let root = TempDir::new().unwrap();
    let real = TempDir::new().unwrap();
    let commit = real.path().join("a".repeat(40));
    let remote = real.path().join("remote/job");
    for dir in [&commit, &remote] {
        fs::create_dir_all(dir).unwrap();
        fs::File::open(dir).unwrap().set_modified(day(0)).unwrap();
    }
    fs::File::create(commit.with_extension("used"))
        .unwrap()
        .set_modified(day(0))
        .unwrap();
    symlink(real.path(), root.path().join("rattle")).unwrap();
    tidy(&root, NOTHING, 2);
    assert!(commit.exists() && remote.exists());
    fs::remove_file(root.path().join("rattle")).unwrap();
    fs::create_dir(root.path().join("rattle")).unwrap();
    symlink(
        real.path().join("remote"),
        root.path().join("rattle/remote"),
    )
    .unwrap();
    tidy(&root, NOTHING, 2);
    assert!(remote.exists());
}

/// A process that another thread starts has our open files until it runs its own program. A duplicate shares the lock the same way.
#[test]
fn a_held_lock_goes_with_its_guard() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("lock");
    let lock = crate::store::open_lock(&path).unwrap();
    let held = crate::store::Held::take(lock)
        .unwrap()
        .expect("nobody has it");
    let inherited = held.file().try_clone().unwrap();
    let other = crate::store::open_lock(&path).unwrap();
    assert!(other.try_lock().is_err());
    drop(held);
    other.try_lock().unwrap();
    drop(inherited);
}
