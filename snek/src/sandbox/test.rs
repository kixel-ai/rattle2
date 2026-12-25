use super::*;
use std::sync::Barrier;
use std::sync::atomic::{AtomicUsize, Ordering};

fn shown() -> Shown<'static> {
    let file = |name: &str| (PathBuf::from(name), Digest::of(name.as_bytes()));
    Shown {
        root: "/nix/store/1-root",
        glibc: "/nix/store/2-glibc",
        libraries: file("/run/libraries"),
        passwd: file("/run/passwd"),
        hosts: file("/run/hosts"),
        stdlib: (Path::new("/cache/stdlib"), "3"),
    }
}

fn digest(change: impl FnOnce(&mut Shown)) -> Digest {
    let mut shown = shown();
    change(&mut shown);
    Sealed::new(&shown).digest("script")
}

#[test]
fn the_key_has_all_that_a_step_sees() {
    let same = digest(|_| ());
    let other = Digest::of(b"other");
    let changed = [
        digest(|it| it.root = "/nix/store/4-root"),
        digest(|it| it.glibc = "/nix/store/4-glibc"),
        digest(|it| it.libraries.1 = other),
        digest(|it| it.passwd.1 = other),
        digest(|it| it.hosts.1 = other),
        digest(|it| it.stdlib.1 = "4"),
        Sealed::new(&shown()).digest("another script"),
    ];
    for digest in changed {
        assert_ne!(digest, same);
    }
    // Each word is in it: every option, mount and variable.
    for at in 0..Sealed::new(&shown()).keyed.len() {
        let mut sealed = Sealed::new(&shown());
        sealed.keyed.remove(at);
        assert_ne!(sealed.digest("script"), same, "word {at}");
    }
}

#[test]
fn the_key_lacks_only_where_this_host_has_its_files() {
    let moved = digest(|it| {
        it.libraries.0 = "/elsewhere/1".into();
        it.passwd.0 = "/elsewhere/2".into();
        it.hosts.0 = "/elsewhere/3".into();
        it.stdlib.0 = Path::new("/elsewhere/4");
    });
    assert_eq!(moved, digest(|_| ()));

    let Sealed { words, keyed } = Sealed::new(&shown());
    assert_eq!(words.len(), keyed.len());
    let differ: Vec<_> = words
        .iter()
        .zip(&keyed)
        .filter(|(word, keyed)| word.as_encoded_bytes() != keyed.as_slice())
        .map(|it| it.0.to_str().unwrap())
        .collect();
    let files = ["/run/libraries", "/run/passwd", "/run/hosts"];
    assert_eq!(differ, [&files[..], &["/cache/stdlib"]].concat());
}

#[test]
fn those_that_start_together_share_one_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("roots/libraries");
    let (made, start) = (AtomicUsize::new(0), Barrier::new(8));
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                start.wait();
                let bytes = published(&path, || {
                    made.fetch_add(1, Ordering::Relaxed);
                    Ok(b"whole".to_vec())
                });
                assert_eq!(bytes.unwrap(), b"whole");
            });
        }
    });
    assert_eq!(made.into_inner(), 1);
    // The file and its lock.
    assert_eq!(
        fs::read_dir(folder.path().join("roots")).unwrap().count(),
        2
    );
}

#[test]
fn a_file_that_is_there_is_never_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("libraries");
    // One that doesn't know the lock is first.
    let bytes = published(&path, || {
        fs::write(&path, "first")?;
        Ok(b"second".to_vec())
    });
    assert_eq!(bytes.unwrap(), b"first");
    let bytes = published(&path, || anyhow::bail!("it is there"));
    assert_eq!(bytes.unwrap(), b"first");
}

#[test]
fn what_fails_leaves_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("libraries");
    assert!(published(&path, || anyhow::bail!("no `ldconfig`")).is_err());
    assert!(!path.exists());
    assert_eq!(
        published(&path, || Ok(b"whole".to_vec())).unwrap(),
        b"whole"
    );
}
