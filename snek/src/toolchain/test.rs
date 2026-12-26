use super::*;

/// A cache with a bundle that has this in its compiler, and pins for it.
fn bundled(folder: &Path, compiler: &str) -> (PathBuf, Pins) {
    let made = folder.join("made/stdlib");
    fs::create_dir_all(&made).unwrap();
    fs::write(made.join("rattle"), compiler).unwrap();
    let tar = folder.join("stdlib.tar");
    let mut command = Command::new("tar");
    command.arg("-cf").arg(&tar).arg("-C");
    output(command.arg(folder.join("made")).arg("stdlib")).unwrap();
    let bundle = folder.join("stdlib.tar.zst");
    let packed = zstd::encode_all(&fs::read(tar).unwrap()[..], 1).unwrap();
    fs::write(&bundle, &packed).unwrap();
    let pins = Pins {
        commit: "0".repeat(40),
        compiler: Digest::of(compiler.as_bytes()),
        stdlib_hash: Digest::of(&packed).to_string(),
        release: "stdlib".to_owned(),
        repository: "o/r".to_owned(),
        mir_url: None,
        stdlib: folder.join("cache/stdlib-0"),
        checkout: folder.join("cache/src"),
        shell: String::new(),
    };
    (bundle, pins)
}

#[test]
fn a_bundle_needs_its_pinned_hash() {
    let folder = tempfile::tempdir().unwrap();
    let (bundle, pins) = bundled(folder.path(), "compiler");
    let work = folder.path().join("work");
    fs::create_dir(&work).unwrap();
    unpack(&bundle, &pins, &work).unwrap();
    assert_eq!(fs::read(work.join("stdlib/rattle")).unwrap(), b"compiler");

    let (other, _) = bundled(folder.path(), "another");
    fs::remove_dir_all(work.join("stdlib")).unwrap();
    let refused = unpack(&other, &pins, &work).unwrap_err().to_string();
    assert!(refused.contains("not the pinned"), "{refused}");
    assert!(!work.join("stdlib").exists());
}

#[test]
fn what_another_run_put_in_place_stays() {
    let folder = tempfile::tempdir().unwrap();
    let [ours, theirs] = ["ours", "theirs"].map(|it| folder.path().join(it));
    for it in [&ours, &theirs] {
        fs::create_dir(it).unwrap();
        fs::write(it.join("file"), it.file_name().unwrap().as_encoded_bytes()).unwrap();
    }
    settle(&ours, &theirs).unwrap();
    assert_eq!(fs::read(theirs.join("file")).unwrap(), b"theirs");
    settle(&ours, &folder.path().join("free")).unwrap();
    assert!(!ours.exists());
    assert!(settle(&ours, &folder.path().join("none")).is_err());
}

/// The key of a step has only the path.
#[test]
fn a_root_that_can_change_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("usr")).unwrap();
    let refused = in_store(folder.path()).unwrap_err().to_string();
    assert!(
        refused.contains("isn't a folder in Nix's store"),
        "{refused}"
    );
}

#[test]
fn a_bundle_that_is_here_needs_the_pinned_compiler() {
    let folder = tempfile::tempdir().unwrap();
    let (_, mut pins) = bundled(folder.path(), "compiler");
    fs::create_dir_all(&pins.stdlib).unwrap();
    fs::create_dir_all(&pins.checkout).unwrap();
    fs::write(pins.stdlib.join("rattle"), "compiler").unwrap();
    fetch(&pins).unwrap();
    pins.compiler = Digest::of(b"another");
    let refused = fetch(&pins).unwrap_err().to_string();
    assert!(refused.contains("not the pinned"), "{refused}");
}
