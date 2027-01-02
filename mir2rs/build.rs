//! Computes the same translator source digest as `snek/build/translator.rs` so
//! `mir2rs::build()` can share `~/.cache/snek/rs` with `snek rs emit` and `snek test`.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::{env, fs, io};

const TRANSLATOR_CRATES: [&str; 5] = [
    "mir2rs",
    "rattle-ir",
    "rattle-lower",
    "snek-manifest",
    "mir2rs-rt",
];

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=build.rs");
    let own = env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets it");
    let Some(root) = Path::new(&own).parent() else {
        println!("cargo::rustc-env=MIR2RS_TRANSLATOR_DIGEST=");
        return Ok(());
    };
    // When built outside the workspace (for example as a published build-dependency),
    // sibling crate directories do not exist; emit an empty digest so caching fails closed.
    let in_workspace = ["mir2rs", "rattle-ir", "rattle-lower", "snek-manifest"]
        .iter()
        .all(|name| {
            root.join(name).join("Cargo.toml").is_file() && root.join(name).join("src").is_dir()
        });
    if !in_workspace {
        println!("cargo::rustc-env=MIR2RS_TRANSLATOR_DIGEST=");
        return Ok(());
    }
    let (digest, read) = translator_digest(root)?;
    for path in read {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    println!("cargo::rustc-env=MIR2RS_TRANSLATOR_DIGEST={digest}");
    Ok(())
}

fn translator_digest(root: &Path) -> io::Result<(String, Vec<PathBuf>)> {
    let (mut files, mut read) = (Vec::new(), Vec::new());
    for &name in &TRANSLATOR_CRATES {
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
            hasher.update((part.len() as u64).to_le_bytes());
            hasher.update(part);
        }
        read.push(path);
    }
    let hash = hasher.finalize();
    Ok((hash.iter().map(|it| format!("{it:02x}")).collect(), read))
}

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
    read.push(path);
    Ok(())
}
