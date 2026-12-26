//! The package that came of a crate's proof: Git has its hash, and `snek` keeps the package itself.

use crate::pkg::Package;
use sha2::{Digest, Sha256};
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

/// The hash that this folder has of its package.
fn committed(folder: &Path) -> Result<String> {
    let path = folder.join(HASH);
    let text = read(&path)?;
    let mut lines = text.lines().filter_map(|it| it.split_once("  "));
    let hash = lines.find(|it| it.1 == PACKAGE).map(|it| it.0);
    let hash = hash.filter(|it| is_hash(it));
    let hash = hash.ok_or_else(|| format!("{} has no hash of {PACKAGE}", path.display()))?;
    Ok(hash.to_owned())
}

pub(crate) fn is_hash(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|it| it.is_ascii_hexdigit())
}

/// The SHA-256 of a text, in hexadecimal digits.
pub fn hash_of(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|it| format!("{it:02x}")).collect()
}

/// The JSON of the package of the crate in this folder, which has the hash that the folder says.
pub fn json(folder: &Path) -> Result<Vec<u8>> {
    json_from(&store()?, folder)
}

/// The same from another store.
pub fn json_from(store: &Path, folder: &Path) -> Result<Vec<u8>> {
    let hash = committed(folder)?;
    let path = store.join(file_name(&hash));
    let help = "`snek fetch` gets it, or on x86-64 Linux `snek prove --write` proves it";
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
    Package::read(&json(folder)?)
}

/// The text of a file, or why there is none.
pub fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|error| format!("can't read {}: {error}", path.display()))
}
