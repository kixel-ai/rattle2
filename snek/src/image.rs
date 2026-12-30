//! Link only the declared sources and the imported symbols staged with them.
use crate::sandbox::{Work, finish, process, relative};
use anyhow::{Context, Result, ensure};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

#[cfg(test)]
mod test;

pub fn place(program: &str, path: &str) -> Result<PathBuf> {
    relative(program)?;
    relative(path)?;
    Ok(
        match path
            .strip_prefix("proofs/")
            .filter(|name| PathBuf::from(name).components().count() == 1)
        {
            Some(name) => PathBuf::from(format!("tests/image/.tmp/proofs/{program}.foreign"))
                .join(relative(name)?),
            None => PathBuf::from("tests/image").join(relative(path)?),
        },
    )
}

/// Drops the folders of mbx's Cargo shim, so that `cargo` is the toolchain's own. `mbx setup` writes `mbx-target` beside its shim.
pub fn without_mbx(path: &OsStr) -> Result<OsString> {
    let folders = std::env::split_paths(path)
        .filter(|it| !it.ends_with("mbx/bin") && !it.join("mbx-target").is_file());
    Ok(std::env::join_paths(folders)?)
}

pub fn link(work: &Work<'_>, program: &str, script: &str, text: &mut String) -> Result<u8> {
    relative(script)?;
    ensure!(
        work.path(script).is_file(),
        "missing image script for {program}"
    );
    let mut cmd = work.command("/bin/sh");
    cmd.args([script, "tmp/image"])
        .env("CARGO_NET_OFFLINE", "true");
    if let Some(path) = std::env::var_os("PATH") {
        // mbx would start a cache in the work directory, and its detached
        // collector could still write there while we remove the directory.
        cmd.env("PATH", without_mbx(&path)?);
    }
    // The fetch below fills a private Cargo home from the lockfile, so no
    // image step reads or writes the host's.
    // `Work` may itself be relative when the cache root was configured that
    // way. Cargo and image scripts compare this with the absolute `$PWD`.
    let cargo_home = work.path("").canonicalize()?.join("tmp/cargo");
    cmd.env("CARGO_HOME", cargo_home);
    if let Some(value) = std::env::var_os("RUSTUP_HOME")
        .or_else(|| std::env::home_dir().map(|home| home.join(".rustup").into_os_string()))
    {
        cmd.env("RUSTUP_HOME", value);
    }
    // The sandbox starts with a cleared environment. Pass only values needed
    // by the generic image toolchain, including proxy and TLS configuration.
    for name in [
        "LIBURING_INCLUDE",
        "LIBURING_LIB",
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "NO_PROXY",
        "SSL_CERT_FILE",
        "SSL_CERT_DIR",
        "CARGO_NET_GIT_FETCH_WITH_CLI",
    ] {
        if let Some(value) = std::env::var_os(name) {
            cmd.env(name, value);
        }
    }
    // Fetch what the script's Cargo workspace has locked before it runs. This
    // is the only phase allowed network, and the script stays offline. One
    // that names no manifest uses no Cargo.
    if let Some(manifest) = find_manifest(&work.path("tests/image"), &work.path(script))? {
        let manifest = manifest.to_string_lossy().into_owned();
        let mut fetch = work.command("cargo");
        fetch.env_remove("CARGO_NET_OFFLINE").args([
            "fetch",
            "--locked",
            "--manifest-path",
            &manifest,
        ]);
        for name in [
            "PATH",
            "CARGO_HOME",
            "RUSTUP_HOME",
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "NO_PROXY",
            "SSL_CERT_FILE",
            "SSL_CERT_DIR",
        ] {
            if let Some((_, Some(value))) = cmd.get_envs().find(|(key, _)| *key == name) {
                fetch.env(name, value);
            }
        }
        let fetched = process::output(&mut fetch)?;
        let mut fetched_text = String::new();
        let fetched_code = finish(fetched, &mut fetched_text)?;
        text.push_str(&fetched_text);
        if fetched_code != 0 {
            return Ok(fetched_code);
        }
    }
    let output = process::output(&mut cmd)?;
    let mut messages = String::new();
    let code = finish(output, &mut messages)?;
    text.push_str(&messages.replace(work.path("").to_string_lossy().trim_end_matches('/'), "."));
    if code == 0 {
        let file = work
            .path("tmp/image")
            .symlink_metadata()
            .context("the script deleted the image")?;
        ensure!(file.is_file() && file.len() > 0, "{script} wrote no image");
    }
    Ok(code)
}

fn find_manifest(root: &Path, script: &Path) -> Result<Option<PathBuf>> {
    fn collect(root: &Path, manifests: &mut Vec<PathBuf>) -> Result<()> {
        if !root.is_dir() {
            return Ok(());
        }
        for entry in std::fs::read_dir(root)? {
            let entry = entry?;
            let path = entry.path();
            if path.file_name().is_some_and(|it| it == "Cargo.toml") {
                manifests.push(path.clone());
            }
            if entry.file_type()?.is_dir() {
                collect(&path, manifests)?;
            }
        }
        Ok(())
    }

    let mut manifests = Vec::new();
    collect(root, &mut manifests)?;
    manifests.sort();
    let script = std::fs::read_to_string(script)?;
    let words = script.split_whitespace().map(|word| {
        word.trim_matches(|character| matches!(character, '"' | '\'' | '(' | ')' | ';'))
    });
    // Image scripts may contain several Cargo workspaces. Prefer the manifest
    // that the script actually names, such as native/image rather than the
    // deeper native/bench/image workspace staged beside it.
    Ok(manifests.into_iter().find(|path| {
        let Ok(relative) = path.strip_prefix(root) else {
            return false;
        };
        let relative = relative
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/");
        words.clone().any(|word| {
            word == relative.as_str()
                || (relative.contains('/') && word.ends_with(&format!("/{relative}")))
        })
    }))
}
