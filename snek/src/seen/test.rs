use super::*;
use tempfile::TempDir;

/// Waits until a hash of what was just written may be noted. The kernel's own clock decides that, which no test can move.
pub fn settle(path: &Path) {
    let changed = Stamp::of(&fs::metadata(path).unwrap()).unwrap();
    while !changed.is_settled(SystemTime::now()) {
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn stamp(path: &Path) -> Option<Stamp> {
    Stamp::of(&fs::metadata(path).unwrap())
}

fn named(name: &str) -> Digest {
    Digest::of(name.as_bytes())
}

/// A file, and what a run noted of it.
fn noted() -> (TempDir, PathBuf, PathBuf) {
    let root = TempDir::new().unwrap();
    let (file, seen) = (root.path().join("file"), root.path().join("a/seen"));
    fs::write(&file, "one").unwrap();
    settle(&file);
    let run = Seen::new(seen.clone());
    run.note(named("file"), stamp(&file), Digest::of(b"one"));
    run.save(|_| true).unwrap();
    (root, file, seen)
}

#[test]
fn a_write_of_the_same_size_shows_even_with_the_old_mtime() {
    let (_root, file, seen) = noted();
    let get = || Seen::new(seen.clone()).get(named("file"), stamp(&file));
    assert_eq!(get(), Some(Digest::of(b"one")));
    let was = fs::metadata(&file).unwrap().modified().unwrap();
    fs::write(&file, "two").unwrap();
    let open = File::options().write(true).open(&file).unwrap();
    open.set_modified(was).unwrap();
    assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), was);
    assert_eq!(get(), None);
}

#[test]
fn another_mode_or_file_shows() {
    use std::os::unix::fs::PermissionsExt;
    let (root, file, seen) = noted();
    let get = || Seen::new(seen.clone()).get(named("file"), stamp(&file));
    fs::set_permissions(&file, PermissionsExt::from_mode(0o600)).unwrap();
    fs::set_permissions(&file, PermissionsExt::from_mode(0o644)).unwrap();
    assert_eq!(get(), None);
    let (_root, file, seen) = noted();
    let other = root.path().join("other");
    fs::write(&other, "one").unwrap();
    fs::rename(other, &file).unwrap();
    assert_eq!(
        Seen::new(seen).get(named("file"), stamp(&file)),
        None,
        "it has the same bytes, which nobody read"
    );
}

#[test]
fn a_file_that_changes_as_it_is_read_is_not_noted() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("file");
    fs::write(&path, "one").unwrap();
    let file = File::open(&path).unwrap();
    // It was just written, so another write could leave the same times.
    let written = fs::metadata(&path).unwrap().modified().unwrap();
    let reading = Reading::start(&file, written).unwrap();
    assert_eq!(reading.end(&file).unwrap(), None);
    settle(&path);
    let reading = Reading::start(&file, SystemTime::now()).unwrap();
    assert_eq!(reading.end(&file).unwrap(), stamp(&path));
    let reading = Reading::start(&file, SystemTime::now()).unwrap();
    fs::write(&path, "two").unwrap();
    assert_eq!(reading.end(&file).unwrap(), None);
}

#[test]
fn runs_at_once_keep_what_each_found() {
    let (_root, file, seen) = noted();
    let (first, second) = (Seen::new(seen.clone()), Seen::new(seen.clone()));
    let now = stamp(&file);
    // Both read it before either writes.
    for run in [&first, &second] {
        assert!(run.get(named("file"), now).is_some());
    }
    first.note(named("first"), now, named("1"));
    second.note(named("second"), now, named("2"));
    second.forget(named("file"));
    assert_eq!(second.get(named("file"), now), None);
    first.save(|_| true).unwrap();
    second.save(|_| true).unwrap();
    let last = Seen::new(seen.clone());
    assert_eq!(last.get(named("first"), now), Some(named("1")));
    assert_eq!(last.get(named("second"), now), Some(named("2")));
    assert_eq!(last.get(named("file"), now), None);
    // What is gone goes.
    last.note(named("third"), now, named("3"));
    last.save(|it| it != named("first")).unwrap();
    assert_eq!(Seen::new(seen).get(named("first"), now), None);
}

#[test]
fn no_changed_byte_of_the_notes_is_taken() {
    let (_root, file, seen) = noted();
    let bytes = fs::read(&seen).unwrap();
    assert_eq!(bytes.len(), HEADER.len() + 32 + RECORD);
    for at in 0..bytes.len() {
        let mut other = bytes.clone();
        other[at] ^= 1;
        for damaged in [&other[..], &bytes[..at]] {
            fs::write(&seen, damaged).unwrap();
            assert_eq!(
                Seen::new(seen.clone()).get(named("file"), stamp(&file)),
                None
            );
        }
    }
}
