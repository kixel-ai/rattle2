use super::*;
use tempfile::TempDir;

fn names(folder: &TempDir) -> Vec<String> {
    let names = fs::read_dir(folder.path()).unwrap();
    names
        .map(|it| it.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn only_the_same_bytes_come_back() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("a.mir");
    for (new, comes_back) in [("proven", true), ("other", false)] {
        fs::write(&path, "proven").unwrap();
        let mut older = Older::default();
        older.take(&path).unwrap();
        assert!(!path.exists(), "it stands there while the run goes on");
        let done = older.restore(&path, Digest::of(new.as_bytes()), 0o644);
        assert_eq!((done.unwrap(), path.exists()), (comes_back, comes_back));
        drop(older);
        assert_eq!(names(&folder).len(), usize::from(comes_back));
    }
}

#[test]
fn a_failed_run_leaves_nothing_and_a_killed_one_hides_it() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("a.mir");
    let take = || {
        let mut older = Older::default();
        older.take(&path).unwrap();
        older
    };
    fs::write(&path, "proven").unwrap();
    drop(take());
    assert!(names(&folder).is_empty());

    fs::write(&path, "proven").unwrap();
    std::mem::forget(take());
    assert_eq!(names(&folder), [".a.mir.older"]);
    // The next run has no file to take, and still finds that one.
    let next = take();
    assert!(next.restore(&path, Digest::of(b"proven"), 0o644).unwrap());
    drop(next);
    assert_eq!(names(&folder), ["a.mir"]);
}

/// Rattle's own programs can write where the results are, so what is there could be anything.
#[cfg(unix)]
#[test]
fn a_link_does_not_come_back() {
    let folder = TempDir::new().unwrap();
    let elsewhere = TempDir::new().unwrap();
    let (path, target) = (folder.path().join("a"), elsewhere.path().join("target"));
    fs::write(&target, "proven").unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();
    let mut older = Older::default();
    older.take(&path).unwrap();
    let digest = Digest::of(b"proven");
    assert!(!older.restore(&path, digest, 0o755).unwrap());
    drop(older);
    assert!(names(&folder).is_empty() && target.exists());
}
