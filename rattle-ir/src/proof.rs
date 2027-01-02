//! The package that came of a crate's proof: Git has its hash, and `snek` keeps the package itself.

use crate::pkg::{Package, VerifiedPackage};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;

/// The file with the hashes of what came of a proof, in the folder of its crate.
pub const HASH: &str = "mir/rpkg.sha256";
/// What [`HASH`] calls the package, which it has the hash of before compression.
pub const PACKAGE: &str = "rpkg.json";

/// Where `snek` keeps the packages of all checkouts.
pub fn store() -> Result<PathBuf> {
    let set = std::env::var_os("XDG_CACHE_HOME").filter(|it| !it.is_empty());
    let cache = match set {
        Some(it) => PathBuf::from(it),
        None => std::env::home_dir()
            .ok_or("this user has no home folder")?
            .join(".cache"),
    };
    Ok(cache.join("snek/mir"))
}

/// The name of the file with the package of this hash, on a host and in a release.
pub fn file_name(hash: &str) -> String {
    format!("{hash}.rpkg.zst")
}

/// The hash that this folder has of its package, after checking every sibling
/// named by `mir/rpkg.sha256`.
///
/// The package hash alone is insufficient here. A merge can leave a package
/// hash from one proof beside `sources.sha256` or another MIR file from a
/// different proof. Refuse that directory before any translator reads it.
pub fn committed(folder: &Path) -> Result<String> {
    let path = folder.join(HASH);
    let text = read(&path)?;
    let mut written = BTreeMap::new();
    for line in text.lines() {
        let (hash, name) = line
            .split_once("  ")
            .ok_or_else(|| format!("{} has an invalid line `{line}`", path.display()))?;
        if !is_hash(hash) && name != PACKAGE {
            return Err(format!("{} has an invalid hash for {name}", path.display()));
        }
        if written.insert(name.to_owned(), hash.to_owned()).is_some() {
            return Err(format!("{} names {name} more than once", path.display()));
        }
    }
    let hash = written
        .get(PACKAGE)
        .filter(|hash| is_hash(hash))
        .cloned()
        .ok_or_else(|| format!("{} has no hash of {PACKAGE}", path.display()))?;
    ensure_siblings(&path, &written)?;
    Ok(hash)
}

fn ensure_siblings(path: &Path, written: &BTreeMap<String, String>) -> Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| format!("{} has no folder", path.display()))?;
    let mut actual = BTreeMap::new();
    for entry in std::fs::read_dir(folder)
        .map_err(|error| format!("can't read {}: {error}", folder.display()))?
    {
        let entry = entry.map_err(|error| format!("can't read {}: {error}", folder.display()))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|name| format!("{name:?} in {} isn't UTF-8", folder.display()))?;
        if name
            == path
                .file_name()
                .and_then(|it| it.to_str())
                .unwrap_or_default()
        {
            continue;
        }
        let bytes = std::fs::read(entry.path())
            .map_err(|error| format!("can't read {}: {error}", entry.path().display()))?;
        actual.insert(name, hash_of(&bytes));
    }
    if !written.contains_key("sources.sha256") {
        return Err(format!("{} has no hash of sources.sha256", path.display()));
    }
    // `rpkg.json` is the package in the content-addressed store, not a sibling
    // in this checkout. Every other entry must name exactly one file beside the
    // hash file.
    let mut expected = written.clone();
    expected.remove(PACKAGE);
    if actual != expected {
        let mut names = BTreeMap::new();
        for name in actual.keys().chain(expected.keys()) {
            if actual.get(name) != expected.get(name) {
                names.insert(name, (actual.get(name), expected.get(name)));
            }
        }
        let names: Vec<_> = names.keys().map(|it| it.as_str()).collect();
        return Err(format!(
            "the files in {} aren't those that one proof wrote, as a merge can leave them: {}. On x86-64 Linux, ARM64 Linux or ARM64 macOS, `snek prove --write` writes them again, and deletes any that is no longer made",
            folder.display(),
            names.join(", ")
        ));
    }
    Ok(())
}

pub fn is_hash(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|it| it.is_ascii_digit() || (b'a'..=b'f').contains(&it))
}

/// The SHA-256 of a text, in hexadecimal digits.
pub fn hash_of(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|it| format!("{it:02x}")).collect()
}

/// The hash of these parts, each after its length, as `snek` takes that of several.
pub fn hash_of_parts(parts: &[String]) -> String {
    let mut whole = Vec::new();
    for part in parts {
        whole.extend((part.len() as u64).to_le_bytes());
        whole.extend(part.as_bytes());
    }
    hash_of(&whole)
}

/// The JSON of the package of the crate in this folder, which has the hash that the folder says.
pub fn json(folder: &Path) -> Result<Vec<u8>> {
    json_from(&store()?, folder)
}

/// The same from another store.
pub fn json_from(store: &Path, folder: &Path) -> Result<Vec<u8>> {
    let hash = committed(folder)?;
    json_from_digest(store, &hash)
}

fn json_from_digest(store: &Path, hash: &str) -> Result<Vec<u8>> {
    let path = store.join(file_name(hash));
    let help = "`snek fetch` gets it, or on x86-64 Linux, ARM64 Linux or ARM64 macOS `snek prove --write` proves it";
    let packed =
        std::fs::read(&path).map_err(|_| format!("this host lacks the package {hash}; {help}"))?;
    unpacked(&packed)
        .filter(|it| hash_of(it) == hash)
        .ok_or_else(|| format!("{} is damaged; {help}", path.display()))
}

/// Upper bound on an unpacked `.rpkg.json`, matching `snek-release`'s 512 MiB cap so a forged
/// compressed frame cannot exhaust host memory before SHA-256 verification runs.
const MAX_DECODED: u64 = 512 << 20;

fn unpacked(packed: &[u8]) -> Option<Vec<u8>> {
    #[cfg(feature = "native-zstd")]
    {
        unpacked_native(packed)
    }
    #[cfg(not(feature = "native-zstd"))]
    {
        unpacked_ruzstd(packed)
    }
}

#[cfg(feature = "native-zstd")]
fn unpacked_native(packed: &[u8]) -> Option<Vec<u8>> {
    if packed.is_empty() {
        return None;
    }
    let mut decoder = zstd::stream::read::Decoder::with_buffer(packed)
        .ok()?
        .single_frame();
    // Clamp any frame-header content size hint so a tiny forged frame cannot trigger an OOM allocation.
    let hint = zstd::zstd_safe::get_frame_content_size(packed)
        .ok()
        .flatten()
        .and_then(|size| usize::try_from(size).ok())
        .unwrap_or_else(|| packed.len().saturating_mul(8))
        .min(packed.len().saturating_mul(32))
        .min(MAX_DECODED as usize);
    let mut json = Vec::with_capacity(hint);
    decoder
        .by_ref()
        .take(MAX_DECODED)
        .read_to_end(&mut json)
        .ok()?;
    if decoder.read(&mut [0]).ok()? != 0 {
        return None;
    }
    if !decoder.finish().is_empty() {
        return None;
    }
    Some(json)
}

#[cfg_attr(feature = "native-zstd", allow(dead_code))]
fn unpacked_ruzstd(packed: &[u8]) -> Option<Vec<u8>> {
    if packed.is_empty() {
        return None;
    }
    let mut json = Vec::with_capacity(packed.len().saturating_mul(8).min(MAX_DECODED as usize));
    let mut decoder = ruzstd::decoding::StreamingDecoder::new(packed).ok()?;
    decoder
        .by_ref()
        .take(MAX_DECODED)
        .read_to_end(&mut json)
        .ok()?;
    if decoder.read(&mut [0]).ok()? != 0 {
        return None;
    }
    if !decoder.into_inner().is_empty() {
        return None;
    }
    Some(json)
}

/// A crate folder whose `mir/rpkg.sha256` and sibling files have been verified once.
/// Only [`commit`] constructs this, preserving [`VerifiedPackage`] provenance without
/// re-hashing the `mir/` directory when callers need the digest before loading the package.
#[derive(Clone, Debug)]
pub struct Committed {
    folder: PathBuf,
    digest: String,
}

impl Committed {
    pub fn digest(&self) -> &str {
        &self.digest
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Loads and verifies the `.rpkg.zst` package matching this committed digest.
    pub fn load(self) -> Result<VerifiedPackage> {
        let bytes = json_from_digest(&store()?, &self.digest)?;
        let package = Package::read(&bytes)?;
        Ok(VerifiedPackage::new(package, self.digest, self.folder))
    }
}

/// Canonicalizes `folder` and verifies its committed `mir/rpkg.sha256` and sibling files once.
pub fn commit(folder: &Path) -> Result<Committed> {
    let folder = folder
        .canonicalize()
        .map_err(|error| format!("can't canonicalize {}: {error}", folder.display()))?;
    let digest = committed(&folder)?;
    Ok(Committed { folder, digest })
}

/// The package of the crate in this folder.
pub fn package(folder: &Path) -> Result<Package> {
    Ok(load(folder)?.into_package())
}

/// Load a package and retain the digest that was proven against the folder's
/// committed hash record. This is the only production constructor for the
/// verified-package typestate.
pub fn load(folder: &Path) -> Result<VerifiedPackage> {
    commit(folder)?.load()
}

/// The text of a file, or why there is none.
pub fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|error| format!("can't read {}: {error}", path.display()))
}

#[cfg(test)]
mod test {
    use super::{HASH, PACKAGE, hash_of, is_hash, json_from, unpacked, unpacked_ruzstd};
    use std::path::Path;

    #[test]
    fn hashes_require_lowercase_hex() {
        assert!(is_hash(&"0123456789abcdef".repeat(4)));
        assert!(!is_hash(&"0123456789ABCDEF".repeat(4)));
    }

    #[test]
    fn damaged_or_trailing_rpkg_zst_fails_closed() {
        let crate_dir = Path::new("../rattle/slab");
        let digest = super::committed(crate_dir).expect("slab digest");
        let real_path = super::store()
            .expect("store")
            .join(super::file_name(&digest));
        let real_packed = std::fs::read(&real_path).expect("slab rpkg.zst");
        let expected = unpacked(&real_packed).expect("valid slab rpkg");
        assert_eq!(hash_of(&expected), digest);
        assert_eq!(unpacked_ruzstd(&real_packed), Some(expected.clone()));

        let write_fixture = |packed: &[u8]| -> (tempfile::TempDir, String) {
            let root = tempfile::tempdir().expect("tempdir");
            let store = root.path().join("store");
            let folder = root.path().join("crate");
            let mir = folder.join("mir");
            std::fs::create_dir_all(&store).unwrap();
            std::fs::create_dir_all(&mir).unwrap();
            let sources = b"";
            std::fs::write(mir.join("sources.sha256"), sources).unwrap();
            let rpkg_sha = format!(
                "{digest}  {PACKAGE}\n{}  sources.sha256\n",
                hash_of(sources)
            );
            std::fs::write(folder.join(HASH), rpkg_sha).unwrap();
            std::fs::write(store.join(super::file_name(&digest)), packed).unwrap();
            let error = json_from(&store, &folder).expect_err("must fail closed");
            (root, error)
        };

        // Empty file.
        assert_eq!(unpacked(&[]), None);
        assert_eq!(unpacked_ruzstd(&[]), None);
        let (_, error) = write_fixture(&[]);
        assert!(error.contains("is damaged"), "{error}");

        // Truncated zstd frame.
        let truncated = &real_packed[..real_packed.len() / 2];
        assert_eq!(unpacked(truncated), None);
        assert_eq!(unpacked_ruzstd(truncated), None);
        let (_, error) = write_fixture(truncated);
        assert!(error.contains("is damaged"), "{error}");

        // Corrupted payload byte.
        let mut corrupted = real_packed.clone();
        let mid = corrupted.len() / 2;
        corrupted[mid] ^= 0xff;
        assert!(unpacked(&corrupted).is_none_or(|it| hash_of(&it) != digest));
        assert!(unpacked_ruzstd(&corrupted).is_none_or(|it| hash_of(&it) != digest));
        let (_, error) = write_fixture(&corrupted);
        assert!(error.contains("is damaged"), "{error}");

        // Trailing garbage after a valid frame.
        let mut trailing_garbage = real_packed.clone();
        trailing_garbage.extend_from_slice(b"trailing");
        assert_eq!(unpacked(&trailing_garbage), None);
        assert_eq!(unpacked_ruzstd(&trailing_garbage), None);
        let (_, error) = write_fixture(&trailing_garbage);
        assert!(error.contains("is damaged"), "{error}");

        // Trailing second valid zstd frame (empty valid frame: magic + header + empty last block).
        let mut trailing_frame = real_packed.clone();
        trailing_frame.extend_from_slice(&[0x28, 0xb5, 0x2f, 0xfd, 0x20, 0x00, 0x01, 0x00, 0x00]);
        assert_eq!(unpacked(&trailing_frame), None);
        assert_eq!(unpacked_ruzstd(&trailing_frame), None);
        let (_, error) = write_fixture(&trailing_frame);
        assert!(error.contains("is damaged"), "{error}");
    }
}
