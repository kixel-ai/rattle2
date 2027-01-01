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

fn unpacked(packed: &[u8]) -> Option<Vec<u8>> {
    let mut json = Vec::new();
    let mut decoder = ruzstd::decoding::StreamingDecoder::new(packed).ok()?;
    decoder.read_to_end(&mut json).ok()?;
    Some(json)
}

/// The package of the crate in this folder.
pub fn package(folder: &Path) -> Result<Package> {
    Ok(load(folder)?.into_package())
}

/// Load a package and retain the digest that was proven against the folder's
/// committed hash record. This is the only production constructor for the
/// verified-package typestate.
pub fn load(folder: &Path) -> Result<VerifiedPackage> {
    let folder = folder
        .canonicalize()
        .map_err(|error| format!("can't canonicalize {}: {error}", folder.display()))?;
    let digest = committed(&folder)?;
    let bytes = json_from_digest(&store()?, &digest)?;
    let package = Package::read(&bytes)?;
    Ok(VerifiedPackage::new(package, digest, folder))
}

/// The text of a file, or why there is none.
pub fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|error| format!("can't read {}: {error}", path.display()))
}

#[cfg(test)]
mod test {
    use super::is_hash;

    #[test]
    fn hashes_require_lowercase_hex() {
        assert!(is_hash(&"0123456789abcdef".repeat(4)));
        assert!(!is_hash(&"0123456789ABCDEF".repeat(4)));
    }
}
