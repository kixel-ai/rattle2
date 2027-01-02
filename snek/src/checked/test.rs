use super::*;
use std::fs;
use tempfile::TempDir;

fn used(root: &Path, text: &str) -> Dependencies {
    let (key, outputs) = crate::store::test::kept(root, &[text]);
    Dependencies {
        steps: [key].into(),
        objects: outputs.into_values().collect(),
    }
}

fn tree(root: &Path, part: &str) -> Tree {
    let mut paths = BTreeSet::new();
    walk(root, "rattle", &mut |path, _| {
        paths.insert(path.to_owned());
        Ok(())
    })
    .unwrap();
    Tree::new(root, vec![part.as_bytes().to_vec()], paths).unwrap()
}

fn checkout() -> TempDir {
    let root = TempDir::new().unwrap();
    for (path, text) in [
        ("rattle/a/src/lib.rt", "fn a() {}"),
        ("rattle/c_abi_models/imports.axioms", "an axiom"),
    ] {
        write(&root.path().join(path), text.as_bytes()).unwrap();
    }
    root
}

#[test]
fn target_is_excluded_at_any_depth() {
    assert!(has_ignored_target("/fuzz/target/generated.rt"));
    assert!(has_ignored_target("/target/generated.rt"));
    assert!(!has_ignored_target("/src/target/generated.rt"));
    assert!(!has_ignored_target("/fuzz/generated.rt"));
}

#[test]
fn a_pass_counts_only_for_the_same_bytes() {
    let (root, cache) = (checkout(), TempDir::new().unwrap());
    let (root, cache) = (root.path(), cache.path());
    let now = || SystemTime::now() + Duration::from_secs(1);
    let before = tree(root, "tools");
    let store = Store::open(cache, now()).unwrap();
    assert_eq!(before.said(cache, &store, now()), None);
    before
        .passed(cache, &store, "all proven\n".into(), used(cache, "step"))
        .unwrap();
    let said = |part: &str| tree(root, part).said(cache, &store, now());
    assert_eq!(said("tools").as_deref(), Some("all proven\n"));
    assert_eq!(said("other tools"), None);

    for path in ["rattle/a/src/lib.rt", "rattle/c_abi_models/imports.axioms"] {
        let path = root.join(path);
        let was = fs::read(&path).unwrap();
        fs::write(&path, [&was[..], b" "].concat()).unwrap();
        assert_eq!(said("tools"), None, "{}", path.display());
        fs::write(&path, was).unwrap();
        assert!(said("tools").is_some());
    }

    // A file more, and the same bytes under another name.
    let (new, moved) = (root.join("rattle/new"), root.join("rattle/moved"));
    fs::write(&new, "").unwrap();
    assert_eq!(said("tools"), None);
    fs::remove_file(new).unwrap();
    fs::rename(root.join("rattle/a"), moved).unwrap();
    assert_eq!(said("tools"), None);
}

#[test]
fn a_pass_does_not_last() {
    let (root, cache) = (checkout(), TempDir::new().unwrap());
    let tree = tree(root.path(), "tools");
    let store = Store::open(cache.path(), SystemTime::now()).unwrap();
    tree.passed(
        cache.path(),
        &store,
        String::new(),
        used(cache.path(), "step"),
    )
    .unwrap();
    let at = fs::metadata(tree.path(cache.path())).unwrap();
    let at = at.modified().unwrap();
    assert!(tree.said(cache.path(), &store, at).is_some());
    assert_eq!(tree.said(cache.path(), &store, at + LASTS), None);
    let before = at - Duration::from_secs(1);
    assert_eq!(tree.said(cache.path(), &store, before), None);
}

#[cfg(unix)]
#[test]
fn an_edit_that_was_undone_shows() {
    let root = checkout();
    let path = root.path().join("rattle/a/src/lib.rt");
    crate::seen::test::settle(&path);
    let before = tree(root.path(), "");
    let was = fs::read(&path).unwrap();
    fs::write(&path, "fn b() {}").unwrap();
    fs::write(&path, was).unwrap();
    let after = tree(root.path(), "");
    assert_eq!(before.key, after.key);
    assert_ne!(before, after);
}

#[test]
fn a_pass_checks_only_its_own_receipts_and_packed_objects() {
    let (root, cache) = (checkout(), TempDir::new().unwrap());
    let cache = cache.path();
    let folder = cache.join(FOLDER);
    let tree = tree(root.path(), "tools");
    let used = used(cache, "required");
    let receipt = cache
        .join("steps")
        .join(used.steps.first().unwrap().to_string());
    let object = cache.join(format!("objects/{}.zst", used.objects.first().unwrap()));
    let store = Store::open(cache, SystemTime::now()).unwrap();
    tree.passed(&folder, &store, "passed".into(), used).unwrap();
    drop(store);
    let path = tree.path(&folder);
    let hit = || {
        let now = SystemTime::now() + Duration::from_secs(1);
        let store = Store::open(cache, now).unwrap();
        tree.said(&folder, &store, now).is_some()
    };
    let other = cache
        .join("steps")
        .join(Digest::of(b"another checkout").to_string());
    fs::write(other, "damaged").unwrap();
    assert!(hit());
    for file in [&receipt, &object] {
        let bytes = fs::read(file).unwrap();
        fs::write(file, "damaged").unwrap();
        assert!(!hit());
        fs::remove_file(file).unwrap();
        assert!(!hit());
        fs::write(file, bytes).unwrap();
        assert!(hit());
    }
    let original = fs::read(&path).unwrap();
    let mut json: serde_json::Value = serde_json::from_slice(&original).unwrap();
    assert_eq!(json["version"], 1);
    json["objects"] = serde_json::json!([]);
    fs::write(&path, json.to_string()).unwrap();
    assert!(!hit());
    for old in ["passed", "{}", r#"{"version":0,"said":"passed"}"#] {
        fs::write(&path, old).unwrap();
        assert!(!hit());
    }
}

#[test]
fn eviction_keeps_another_checkouts_pass() {
    let (root, cache) = (checkout(), TempDir::new().unwrap());
    let cache = cache.path();
    let folder = cache.join(FOLDER);
    let old = tree(root.path(), "old");
    let recent = tree(root.path(), "recent");
    let old_step = used(cache, "old step");
    let old_key = *old_step.steps.first().unwrap();
    let new_step = used(cache, "new step");
    let new_key = *new_step.steps.first().unwrap();
    // Exercise both kinds of intersection independently.
    let by_object = tree(root.path(), "old output");
    let with_old_object = Dependencies {
        steps: [new_key].into(),
        objects: old_step.objects.clone(),
    };
    let store = Store::open(cache, SystemTime::now()).unwrap();
    by_object
        .passed(&folder, &store, "another".into(), with_old_object)
        .unwrap();
    old.passed(&folder, &store, "old".into(), old_step).unwrap();
    recent
        .passed(&folder, &store, "new".into(), new_step)
        .unwrap();
    drop(store);
    let legacy = folder.join(Digest::of(b"legacy").to_string());
    fs::write(&legacy, "an old answer").unwrap();
    File::options()
        .write(true)
        .open(cache.join("steps").join(old_key.to_string()))
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH)
        .unwrap();
    let limits = crate::store::Limits {
        age: LASTS,
        size: u64::MAX,
    };
    let now = SystemTime::now() + Duration::from_secs(1);
    let done = crate::store::collect(cache, limits, now, false).unwrap();
    assert_eq!((done.entries, done.objects), (1, 1));
    assert!(!legacy.exists() && !old.path(&folder).exists() && !by_object.path(&folder).exists());
    let store = Store::open(cache, now).unwrap();
    assert_eq!(recent.said(&folder, &store, now).as_deref(), Some("new"));
}

#[test]
fn the_running_program_hashes_the_same_on_all_threads() {
    #[cfg(target_os = "macos")]
    open_own().unwrap();
    let file = File::open(std::env::current_exe().unwrap()).unwrap();
    let whole = hash(&file).unwrap();
    let start = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                start.wait();
                for _ in 0..4 {
                    assert_eq!(own().unwrap(), whole);
                }
            });
        }
    });
}

#[test]
fn a_pass_counts_only_for_the_same_hosted_code() {
    let root = checkout();
    let object = root.path().join("heap.o");
    fs::write(&object, "one").unwrap();
    let heap = format!("heap:{}", object.display());
    let key = |allocator: Option<&str>, cgus: Option<&str>, features: Option<&str>| {
        let parts = hosted_codegen(|name| {
            let it = match name {
                "MIR2LLVM_HOSTED_ALLOCATOR" => allocator,
                "MIR2LLVM_HOSTED_CGUS" => cgus,
                "MIR2LLVM_HOSTED_FEATURES" => features,
                other => panic!("{other}"),
            };
            it.map(OsString::from)
        });
        Tree::new(root.path(), parts.unwrap(), BTreeSet::new())
            .unwrap()
            .key
    };
    let all = || {
        [
            key(None, None, None),
            key(Some(""), None, None),
            key(None, Some("4"), None),
            key(Some("4"), None, None),
            key(None, Some("8"), None),
            key(None, None, Some("+sha")),
            key(None, Some("+sha"), None),
            key(Some(&heap), None, None),
        ]
    };
    let before = all();
    assert_eq!(BTreeSet::from(before).len(), before.len());
    assert_eq!(all(), before);
    // The path alone doesn't say what is linked.
    fs::write(&object, "two").unwrap();
    let after = all();
    assert_eq!(after[..7], before[..7]);
    assert_ne!(after[7], before[7]);
    fs::remove_file(object).unwrap();
    assert!(hosted_codegen(|_| Some(OsString::from(&heap))).is_err());
}

#[test]
fn a_run_that_used_a_seed_notes_no_pass() {
    let (root, seed, cache) = (checkout(), TempDir::new().unwrap(), TempDir::new().unwrap());
    let (seed, cache) = (seed.path(), cache.path());
    let tree = tree(root.path(), "tools");
    let seeded = *used(seed, "seeded").steps.first().unwrap();
    let (key, outputs) = crate::store::test::kept(cache, &["own"]);
    let own = || Dependencies {
        steps: [key].into(),
        objects: outputs.values().copied().collect(),
    };
    let store = Store::open_with_seed(cache, Some(seed.into()), SystemTime::now()).unwrap();
    store.look(seeded, crate::store::Trust::Bytes);
    tree.passed(cache, &store, "passed".into(), own()).unwrap();
    assert!(!tree.path(cache).exists());
    drop(store);
    // One that had a seed and took nothing from it does.
    let store = Store::open_with_seed(cache, Some(seed.into()), SystemTime::now()).unwrap();
    tree.passed(cache, &store, "passed".into(), own()).unwrap();
    assert!(tree.path(cache).exists());
}
