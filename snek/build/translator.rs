//! The hash of what decides the Rust that `mir2rs` writes. `build.rs` and a test of it share this.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::{fs, io};

/// The crates that write the Rust, and the runtime that they put beside it. The last may not be there.
const CRATES: [&str; 3] = ["mir2rs", "rattle-ir", "mir2rs-rt"];

/// The hash of the manifest and the sources of each, and every file and folder that this read.
pub fn digest(root: &Path) -> io::Result<(String, Vec<PathBuf>)> {
    let (mut files, mut read) = (Vec::new(), Vec::new());
    for name in CRATES {
        if name == "mir2rs-rt" && !root.join(name).exists() {
            continue;
        }
        files.push(format!("{name}/Cargo.toml"));
        list(root, format!("{name}/src"), &mut files, &mut read)?;
    }
    files.sort();
    let mut hasher = Sha256::new();
    for file in files {
        let path = root.join(&file);
        let bytes = fs::read(&path)
            .map_err(|it| io::Error::new(it.kind(), format!("{}: {it}", path.display())))?;
        for part in [file.as_bytes(), &bytes] {
            // So no other files have the same hash.
            hasher.update((part.len() as u64).to_le_bytes());
            hasher.update(part);
        }
        read.push(path);
    }
    let hash = hasher.finalize();
    Ok((hash.iter().map(|it| format!("{it:02x}")).collect(), read))
}

/// Adds the files below this folder, whose names have the same `/` on each host.
fn list(
    root: &Path,
    folder: String,
    files: &mut Vec<String>,
    read: &mut Vec<PathBuf>,
) -> io::Result<()> {
    let path = root.join(&folder);
    for entry in fs::read_dir(&path)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| io::Error::other(format!("{} isn't UTF-8", entry.path().display())))?;
        let name = format!("{folder}/{name}");
        if entry.file_type()?.is_dir() {
            list(root, name, files, read)?;
        } else {
            files.push(name);
        }
    }
    // Cargo sees a new file by its folder.
    read.push(path);
    Ok(())
}
