//! The texts that came of a crate's proof: Git has the hash of its MIR, and `snek` keeps the MIR itself.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;

/// The file with the hashes of what came of a proof, in the folder of its crate.
pub const HASH: &str = "mir/program.sha256";
/// The file with a crate's public items, in its folder.
pub const INTERFACE: &str = "mir/interface.txt";

/// Where `snek` keeps the MIR of all checkouts.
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

/// The hash that the folder has of this file from its proof.
fn committed(folder: &Path, file: &str) -> Result<String> {
    let path = folder.join(HASH);
    let text = read(&path)?;
    let mut lines = text.lines().filter_map(|it| it.split_once("  "));
    let hash = lines
        .find(|it| it.1 == file)
        .map(|it| it.0)
        .filter(|it| is_hash(it));
    let hash = hash.ok_or(format!("{} has no hash of {file}", path.display()))?;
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

/// Where the MIR of the crate in this folder is on this host if it is there, and its hash.
fn stored(folder: &Path) -> Result<(PathBuf, String)> {
    let hash = committed(folder, "program.mir")?;
    Ok((store()?.join(format!("{hash}.mir")), hash))
}

/// The MIR of the crate in this folder, which has the hash that the folder says.
pub fn mir(folder: &Path) -> Result<String> {
    let (path, hash) = stored(folder)?;
    let help = "`just fetch` gets it, or on x86-64 Linux `just mir` proves it";
    let bytes =
        std::fs::read(&path).map_err(|_| format!("this host lacks the MIR {hash}; {help}"))?;
    if hash_of(&bytes) != hash {
        return Err(format!("{} is damaged; {help}", path.display()));
    }
    String::from_utf8(bytes).map_err(|_| format!("{} isn't UTF-8", path.display()))
}

/// What the public items of the crate in this folder ask of a caller. This fails if it is of another proof than the MIR.
pub fn interface(folder: &Path) -> Result<String> {
    let text = read(&folder.join(INTERFACE))?;
    if hash_of(text.as_bytes()) == committed(folder, "interface.txt")? {
        return Ok(text);
    }
    Err(format!(
        "{INTERFACE} didn't come with this MIR; on x86-64 Linux `just mir` writes both"
    ))
}

/// The text of a file, or why there is none.
pub fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|error| format!("can't read {}: {error}", path.display()))
}
