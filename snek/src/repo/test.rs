use super::*;
use snek::explain::Was;
use std::os::unix::fs::symlink;
use tempfile::TempDir;

fn checkout() -> (TempDir, Repo, Store) {
    let folder = TempDir::new().unwrap();
    let root = fs::canonicalize(folder.path()).unwrap();
    for (path, text) in [
        ("src/lib.rt", "fn f() {}"),
        ("proofs/lib/f.antt", "module f"),
        ("README.md", "no part"),
    ] {
        let path = root.join("rattle/a").join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let store = Store::open(&root.join("cache"), std::time::SystemTime::now()).unwrap();
    (folder, Repo { root }, store)
}

#[test]
fn a_crate_is_its_four_folders() {
    let (_folder, repo, store) = checkout();
    let found = repo.read(&repo.root.join("rattle/a"), &store).unwrap();
    assert_eq!(found.folder, "rattle/a");
    let files: Vec<_> = found
        .files
        .iter()
        .map(|it| (it.0.as_str(), *it.1))
        .collect();
    assert_eq!(
        files,
        [
            ("proofs/lib/f.antt", Digest::of(b"module f")),
            ("src/lib.rt", Digest::of(b"fn f() {}"))
        ]
    );
    assert!(!found.is_foreign);
    let foreign = repo.root.join("rattle/a/src/foreign.rt");
    fs::write(foreign, "unsafe extern \"C\" {}").unwrap();
    let found = repo.read(&repo.root.join("rattle/a"), &store).unwrap();
    assert!(found.is_foreign);
}

#[test]
fn a_link_is_refused() {
    for link in ["src/key.rt", "specs"] {
        let (_folder, repo, store) = checkout();
        let folder = repo.root.join("rattle/a");
        symlink("/etc/hostname", folder.join(link)).unwrap();
        let refused = repo.read(&folder, &store).unwrap_err();
        assert!(
            format!("{refused:#}").contains(&format!("{link} is no file or folder")),
            "{refused:#}"
        );
    }
}

#[test]
fn a_record_with_more_in_it_is_refused() {
    let (_folder, repo, _store) = checkout();
    let read = || repo.record("rattle/a", Target::Mir);
    assert!(read().unwrap().is_none());
    let record = Record {
        was: Was::Proven,
        only: Vec::new(),
        steps: Vec::new(),
    };
    repo.set_record("rattle/a", Target::Mir, &record).unwrap();
    assert_eq!(read().unwrap(), Some(record.clone()));
    assert!(repo.record("rattle/a", Target::Trial).unwrap().is_none());
    let path = repo.record_path("rattle/a", Target::Mir);
    for text in [
        "",
        "{}",
        "{\"was\":\"proven\",\"only\":null,\"steps\":[],\"now\":\"proven\"}",
    ] {
        fs::write(&path, text).unwrap();
        assert!(format!("{:#}", read().unwrap_err()).contains("delete it"));
    }
    // What older checkouts still have.
    for (only, expected) in [
        ("null", &[][..]),
        ("\"f\"", &["f"]),
        ("[\"f\",\"g\"]", &["f", "g"]),
    ] {
        let text = format!("{{\"was\":\"trial\",\"only\":{only},\"steps\":[]}}");
        fs::write(&path, text).unwrap();
        assert_eq!(read().unwrap().unwrap().only, expected);
    }
    // A copy with a planted bug leaves none.
    repo.set_record(".tmp/a", Target::Mir, &record).unwrap();
    assert!(repo.record(".tmp/a", Target::Mir).unwrap().is_none());
}

#[test]
fn a_file_replaces_a_link_and_follows_none() {
    let (_folder, repo, _store) = checkout();
    let (target, link) = (repo.root.join("target"), repo.root.join("link"));
    fs::write(&target, "ours").unwrap();
    symlink(&target, &link).unwrap();
    write(&link, b"new").unwrap();
    assert_eq!(
        (fs::read(&target).unwrap(), fs::read(&link).unwrap()),
        (b"ours".to_vec(), b"new".to_vec())
    );
    place(&link, |_| bail!("no")).unwrap_err();
    assert_eq!(fs::read(&link).unwrap(), b"new");
}

#[test]
fn a_foreign_declaration_is_seen() {
    for it in [
        "unsafe extern \"C\" {",
        "extern\n\"Rust\" {}",
        "extern {",
        "extern /* a comment */ \"C\" {",
        "extern \"Rattle\" {} extern \"C\" fn f() {}",
    ] {
        assert!(declares_foreign(it.as_bytes()), "{it}");
    }
    for it in ["unsafe extern \"Rattle\" {", "external \"C\"", "fn f() {}"] {
        assert!(!declares_foreign(it.as_bytes()), "{it}");
    }
}
