use super::cache::*;
use crate::store::Limits;
use snek::Digest;
use std::fs;
use std::time::Duration;
use std::time::SystemTime;
use tempfile::TempDir;

fn files(text: &str) -> Files {
    [("lib.rs", "mod mir;"), ("mir.rs", text)]
        .map(|(name, text)| (name.to_owned(), text.to_owned()))
        .to_vec()
}

fn cache() -> (TempDir, Cache) {
    let folder = TempDir::new().unwrap();
    let cache = Cache::new(folder.path());
    (folder, cache)
}

#[test]
fn it_gives_what_it_got_and_nothing_damaged() {
    let (_folder, cache) = cache();
    let [key, other] = [b"a", b"b"].map(|it| Digest::of(it));
    assert_eq!(cache.get(key), None);
    cache.put(key, &files("one")).unwrap();
    // As two runs do that both missed it.
    cache.put(key, &files("one")).unwrap();
    assert_eq!(cache.get(key), Some(files("one")));
    assert_eq!(cache.get(other), None);

    let folder = cache.root.join(key.to_string());
    for damage in [
        &(|| fs::write(folder.join("mir.rs"), "two").unwrap()) as &dyn Fn(),
        &|| fs::remove_file(folder.join("mir.rs")).unwrap(),
        &|| fs::write(folder.join(SUMS), "").unwrap(),
        &|| fs::remove_file(folder.join(SUMS)).unwrap(),
    ] {
        damage();
        assert_eq!(cache.get(key), None);
        cache.put(key, &files("one")).unwrap();
        assert_eq!(cache.get(key), Some(files("one")));
    }
    cache.put(key, &files("one")).unwrap();
    let sums = folder.join(SUMS);
    let text = fs::read_to_string(&sums).unwrap();
    fs::write(&sums, &text[..text.len() - 1]).unwrap();
    assert_eq!(
        cache.get(key),
        None,
        "a truncated sealed sums file must miss"
    );
    assert_eq!(fs::read_dir(&cache.root).unwrap().count(), 1);
}

#[test]
fn publishing_and_aggressive_collection_can_overlap() {
    let (_folder, cache) = cache();
    let key = Digest::of(b"entry");
    let files = files("one");
    let start = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            start.wait();
            for _ in 0..16 {
                cache.put(key, &files).unwrap();
            }
        });
        start.wait();
        for _ in 0..16 {
            cache
                .collect(
                    Limits {
                        size: 0,
                        age: Duration::ZERO,
                    },
                    SystemTime::now(),
                    false,
                )
                .unwrap();
        }
    });
    cache.put(key, &files).unwrap();
    assert_eq!(cache.get(key), Some(files));
}

#[test]
fn what_was_used_last_stays_longest() {
    let (_folder, cache) = cache();
    let now = SystemTime::now();
    let day = Duration::from_secs(24 * 60 * 60);
    let limits = |size| Limits {
        age: day * 30,
        size: size * SHARE,
    };
    let empty = cache.collect(limits(0), now, false).unwrap();
    assert_eq!(empty, Collected::default());

    let keys = [b"0", b"1", b"2"].map(|it| Digest::of(it));
    for (key, days) in keys.iter().zip([1, 2, 31]) {
        cache.put(*key, &files("text")).unwrap();
        let sums = cache.root.join(key.to_string()).join(SUMS);
        let sums = fs::File::options().write(true).open(sums).unwrap();
        sums.set_modified(now - day * days).unwrap();
    }
    let (_, size, _) = measure(&cache.root.join(keys[0].to_string())).unwrap();
    let there = || keys.map(|it| cache.root.join(it.to_string()).exists());

    let expected = Collected {
        files: 3,
        freed: size,
        left: 2 * size,
    };
    // One is too old.
    assert_eq!(cache.collect(limits(1 << 30), now, true).unwrap(), expected);
    assert_eq!(there(), [true; 3]);
    assert_eq!(
        cache.collect(limits(1 << 30), now, false).unwrap(),
        expected
    );
    assert_eq!(there(), [true, true, false]);
    // And one too many.
    cache.collect(limits(size), now, false).unwrap();
    assert_eq!(there(), [true, false, false]);
}
