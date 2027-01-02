//! Shared digest-verified access to `~/.cache/snek/rs` for `mir2rs::build()`.
//!
//! Uses the exact on-disk layout and cache key as `snek/src/rs.rs` + `snek/src/rs/cache.rs`:
//! `<cache>/snek/rs/<key>/sums` sealing `<digest>  <name>` for every generated file.
//! Any tampered, missing, extra, or half-written entry counts as a miss and is rebuilt.

use crate::Goal;
use snek_manifest::Digest;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

const SUMS: &str = "sums";
pub(crate) const EXPECTED_FILES: [&str; 6] =
    ["api.rs", "lib.rs", "mir.rs", "mir.map", "rt.rs", "simd.rs"];

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Returns `<cache>/snek/rs`, beside `rattle_ir::proof::store()` (`<cache>/snek/mir`).
pub(crate) fn root() -> Option<PathBuf> {
    let mir = rattle_ir::proof::store().ok()?;
    Some(mir.with_file_name("rs"))
}

/// Computes the exact same cache key as `snek/src/rs.rs::rust`.
pub(crate) fn key(
    mir_hex: &str,
    translator: &str,
    manifest: &str,
    trusted: &str,
    goal: Goal,
    exports: Option<&[String]>,
) -> Option<Digest> {
    if translator.is_empty() {
        return None;
    }
    let mir: Digest = mir_hex.parse().ok()?;
    let word: &[u8] = match goal {
        Goal::Speed => b"speed",
        Goal::Size => b"size",
    };
    let parts = [
        mir.as_bytes(),
        translator.as_bytes(),
        manifest.as_bytes(),
        trusted.as_bytes(),
        word,
    ];
    let words = exports.unwrap_or_default().iter().map(String::as_bytes);
    Some(Digest::of_parts(parts.into_iter().chain(words)))
}

/// Reads and verifies all 6 generated files for `key` from `rs_root`.
/// Returns `None` on any missing, tampered, truncated, extra, or half-written entry.
pub(crate) fn get(rs_root: &Path, key: Digest) -> Option<[(&'static str, String); 6]> {
    let folder = rs_root.join(key.to_string());
    let sums = fs::read_to_string(folder.join(SUMS)).ok()?;
    let (seal, body) = sums.split_once("  __sums__\n")?;
    if Digest::of(body.as_bytes()).to_string() != seal {
        return None;
    }
    let mut found = BTreeMap::new();
    for line in body.lines() {
        let (digest, name) = line.split_once("  ")?;
        if name.contains(['/', '\\']) || name == "." || name == ".." {
            return None;
        }
        let &static_name = EXPECTED_FILES.iter().find(|&&expected| expected == name)?;
        let text = fs::read_to_string(folder.join(static_name)).ok()?;
        if Digest::of(text.as_bytes()).to_string() != digest {
            return None;
        }
        if found.insert(static_name, text).is_some() {
            return None;
        }
    }
    if found.len() != EXPECTED_FILES.len() {
        return None;
    }
    // Touch mtime so `snek`'s LRU collector keeps recently used entries.
    let _ = OpenOptions::new()
        .write(true)
        .open(folder.join(SUMS))
        .and_then(|file| file.set_modified(SystemTime::now()));
    let mut result = Vec::with_capacity(EXPECTED_FILES.len());
    for name in EXPECTED_FILES {
        let text = found.remove(name)?;
        result.push((name, text));
    }
    result.try_into().ok()
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn create_temp_dir(rs_root: &Path) -> std::io::Result<TempDirGuard> {
    let pid = std::process::id();
    for _ in 0..64 {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let candidate = rs_root.join(format!(".tmp-mir2rs-{pid}-{seq}"));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(TempDirGuard(candidate)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "could not allocate temporary cache directory",
    ))
}

fn open_lock(path: &Path) -> std::io::Result<File> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
}

/// Atomically publishes verified generated files into `rs_root/<key>`, matching `snek/src/rs/cache.rs`.
pub(crate) fn put(
    rs_root: &Path,
    key: Digest,
    files: &[(&'static str, String); 6],
) -> std::io::Result<()> {
    fs::create_dir_all(rs_root)?;
    let lock = open_lock(&rs_root.with_extension("lock"))?;
    lock.lock()?;
    let staging = create_temp_dir(rs_root)?;
    let mut sums = String::new();
    for (name, text) in files {
        fs::write(staging.0.join(name), text)?;
        sums.push_str(&format!("{}  {name}\n", Digest::of(text.as_bytes())));
    }
    let sealed = format!("{}  __sums__\n{sums}", Digest::of(sums.as_bytes()));
    fs::write(staging.0.join(SUMS), sealed)?;
    let place = rs_root.join(key.to_string());
    if fs::rename(&staging.0, &place).is_err() && get(rs_root, key).is_none() {
        // Replace a damaged or half-written entry left in place.
        let _ = fs::remove_dir_all(&place);
        fs::rename(&staging.0, &place)?;
    }
    let _ = lock.unlock();
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    fn sample(mir: &str) -> [(&'static str, String); 6] {
        [
            ("api.rs", "pub fn f() {}".into()),
            ("lib.rs", "mod api; mod mir;".into()),
            ("mir.rs", mir.into()),
            ("mir.map", "1:1".into()),
            ("rt.rs", "// rt".into()),
            ("simd.rs", "// simd".into()),
        ]
    }

    #[test]
    fn key_covers_mir_translator_manifest_trusted_and_goal() {
        let mir = Digest::of(b"mir1").to_string();
        let mir2 = Digest::of(b"mir2").to_string();
        let tr = Digest::of(b"tr1").to_string();
        let tr2 = Digest::of(b"tr2").to_string();
        assert_eq!(key(&mir, "", "[rs]", "none ", Goal::Speed, None), None);
        let base = key(&mir, &tr, "[rs]", "none ", Goal::Speed, None).unwrap();
        assert_ne!(
            base,
            key(&mir2, &tr, "[rs]", "none ", Goal::Speed, None).unwrap()
        );
        assert_ne!(
            base,
            key(&mir, &tr2, "[rs]", "none ", Goal::Speed, None).unwrap()
        );
        assert_ne!(
            base,
            key(&mir, &tr, "[rs]\n# x", "none ", Goal::Speed, None).unwrap()
        );
        assert_ne!(
            base,
            key(&mir, &tr, "[rs]", "none m", Goal::Speed, None).unwrap()
        );
        assert_ne!(
            base,
            key(&mir, &tr, "[rs]", "none ", Goal::Size, None).unwrap()
        );
        let exports = vec!["a::b".to_owned()];
        assert_ne!(
            base,
            key(&mir, &tr, "[rs]", "none ", Goal::Speed, Some(&exports)).unwrap()
        );
    }

    #[test]
    #[cfg_attr(miri, ignore = "it makes folders, which Miri refuses")]
    fn tampered_or_half_written_entries_miss_and_rebuild() {
        let dir = tempfile::tempdir().unwrap();
        let rs_root = dir.path().join("rs");
        let k = Digest::of(b"cache-key");
        let files = sample("fn one() {}");
        assert_eq!(get(&rs_root, k), None);

        put(&rs_root, k, &files).unwrap();
        assert_eq!(get(&rs_root, k), Some(files.clone()));

        let entry = rs_root.join(k.to_string());

        // 1. Tampered generated file contents.
        fs::write(entry.join("mir.rs"), "fn evil() {}").unwrap();
        assert_eq!(get(&rs_root, k), None, "tampered mir.rs must miss");
        put(&rs_root, k, &files).unwrap();
        assert_eq!(get(&rs_root, k), Some(files.clone()));

        // 2. Half-written entry (missing file).
        fs::remove_file(entry.join("mir.rs")).unwrap();
        assert_eq!(get(&rs_root, k), None, "missing mir.rs must miss");
        put(&rs_root, k, &files).unwrap();
        assert_eq!(get(&rs_root, k), Some(files.clone()));

        // 3. Half-written / truncated sums file.
        let sums = fs::read_to_string(entry.join(SUMS)).unwrap();
        fs::write(entry.join(SUMS), &sums[..sums.len() / 2]).unwrap();
        assert_eq!(get(&rs_root, k), None, "truncated sums must miss");
        put(&rs_root, k, &files).unwrap();
        assert_eq!(get(&rs_root, k), Some(files.clone()));

        // 4. Empty directory without sums (half-written).
        fs::remove_file(entry.join(SUMS)).unwrap();
        assert_eq!(get(&rs_root, k), None, "missing sums must miss");
        put(&rs_root, k, &files).unwrap();
        assert_eq!(get(&rs_root, k), Some(files.clone()));

        // 5. Re-sealed sums missing one of the 6 expected files.
        let body = format!("{}  lib.rs\n", Digest::of(files[1].1.as_bytes()));
        let forged = format!("{}  __sums__\n{body}", Digest::of(body.as_bytes()));
        fs::write(entry.join(SUMS), forged).unwrap();
        assert_eq!(get(&rs_root, k), None, "incomplete file set must miss");
        put(&rs_root, k, &files).unwrap();
        assert_eq!(get(&rs_root, k), Some(files));
    }
}
