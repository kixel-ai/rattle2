use super::*;
use tempfile::TempDir;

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
fn a_pass_counts_only_for_the_same_bytes() {
    let (root, cache) = (checkout(), TempDir::new().unwrap());
    let (root, cache) = (root.path(), cache.path());
    let now = || SystemTime::now() + Duration::from_secs(1);
    let before = tree(root, "tools");
    assert_eq!(before.said(cache, now()), None);
    before.passed(cache, "all proven\n").unwrap();
    let said = |part: &str| tree(root, part).said(cache, now());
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
    tree.passed(cache.path(), "").unwrap();
    let at = fs::metadata(tree.path(cache.path())).unwrap();
    let at = at.modified().unwrap();
    assert!(tree.said(cache.path(), at).is_some());
    assert_eq!(tree.said(cache.path(), at + LASTS), None);
    let before = at - Duration::from_secs(1);
    assert_eq!(tree.said(cache.path(), before), None);
}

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
