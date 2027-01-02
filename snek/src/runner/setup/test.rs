use super::*;

#[test]
fn failed_publication_removes_the_staging_directory() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("runner");
    fs::write(dir.with_extension("old"), "not a directory").unwrap();
    let staged = tempfile::Builder::new()
        .prefix(".install.")
        .tempdir_in(root.path())
        .unwrap();
    let path = staged.path().to_owned();
    assert!(publish(staged, &dir).is_err());
    assert!(!path.exists());
}

#[test]
fn loading_a_runner_during_replacement_sees_the_complete_install() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("runner");
    let lock = crate::store::open_lock(dir.with_extension("lock")).unwrap();
    lock.lock().unwrap();
    let installed = tempfile::tempdir_in(root.path()).unwrap();
    let program = installed.path().join("snek_runner");
    fs::write(&program, "replacement").unwrap();
    crate::store::set_mode(&program, 0o755).unwrap();
    let digest = hash(&program).unwrap();
    let hints = vec![7; (READERS - 1) * 32];
    let seal = Digest::of_parts([digest.as_bytes(), &hints]);
    fs::write(installed.path().join("states"), &hints).unwrap();
    fs::write(installed.path().join("sha256"), seal.as_bytes()).unwrap();
    std::thread::scope(|scope| {
        let (start, started) = std::sync::mpsc::sync_channel(0);
        let dir = &dir;
        let copy = root.path().join("copy");
        let read = scope.spawn(move || {
            start.send(()).unwrap();
            loaded(dir, Some(&copy)).unwrap()
        });
        started.recv().unwrap();
        publish(installed, dir).unwrap();
        lock.unlock().unwrap();
        let checked = read.join().unwrap();
        assert_eq!((checked.digest, checked.hints), (digest, hints));
    });
}

#[test]
fn setup_rejects_replaced_or_missing_printing_helpers() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let program = dir.join("snek_runner");
    fs::write(&program, "runner").unwrap();
    crate::store::set_mode(&program, 0o755).unwrap();
    let hints = vec![7; (READERS - 1) * 32];
    fs::write(dir.join("states"), &hints).unwrap();
    let helper = dir.join("mirtext");
    fs::write(&helper, "original").unwrap();
    let seal = Installed::read(dir, hash(&program).unwrap(), hints)
        .unwrap()
        .seal();
    fs::write(dir.join("sha256"), seal.as_bytes()).unwrap();
    assert_eq!(
        loaded_locked(dir, None).unwrap().printers["mirtext"],
        b"original"
    );
    fs::write(&helper, "modified").unwrap();
    let refused = || {
        assert!(
            loaded_locked(dir, None)
                .err()
                .unwrap()
                .to_string()
                .contains("printing helper changed")
        )
    };
    refused();
    fs::remove_file(helper).unwrap();
    refused();
}
