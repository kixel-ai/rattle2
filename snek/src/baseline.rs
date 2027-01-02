//! Load a Rattle package of a release baseline.

use anyhow::{Context, Result, bail, ensure};
use rattle_ir::pkg::{self, Package};
use serde::Deserialize;
use std::fs;
use std::io::Read;
use std::path::Path;
use tempfile::NamedTempFile;

/// The baseline state used by release checks.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum Baseline {
    Loaded(Package),
    /// One of schema 1, whose readers know less than now.
    First(Package),
    Second(Package),
    OlderSchema {
        version: u32,
    },
}

/// Load the package that the `mir/rpkg.sha256` of a crate in an extracted baseline names.
///
/// `cache` is normally `~/.cache/snek`; a missing object is fetched from `mir-url` and installed atomically.
pub fn load(folder: &Path, cache: &Path, mir_url: Option<&str>) -> Result<Baseline> {
    let path = folder.join(rattle_ir::proof::HASH);
    let hashes = fs::read(&path).with_context(|| format!("can't read {}", path.display()))?;
    load_hash(&hashes, cache, mir_url)
}

fn is_hash(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|it| it.is_ascii_hexdigit())
}

fn schema_version(bytes: &[u8]) -> Result<u32> {
    #[derive(serde::Deserialize)]
    struct Header {
        schema_version: u32,
    }
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    decoder.disable_recursion_limit();
    Ok(Header::deserialize(&mut decoder)
        .context("package has no schema_version")?
        .schema_version)
}

fn load_hash(hash_file: &[u8], cache: &Path, mir_url: Option<&str>) -> Result<Baseline> {
    let text = std::str::from_utf8(hash_file).context("baseline rpkg.sha256 is not UTF-8")?;
    let hash = text.lines().find_map(|line| {
        let (hash, name) = line.split_once("  ")?;
        (name == rattle_ir::proof::PACKAGE && is_hash(hash)).then_some(hash)
    });
    let Some(hash) = hash else {
        bail!(
            "baseline rpkg.sha256 has no valid hash of {}",
            rattle_ir::proof::PACKAGE
        )
    };
    let folder = cache.join("mir");
    fs::create_dir_all(&folder).with_context(|| format!("can't create {}", folder.display()))?;
    let path = folder.join(format!("{hash}.rpkg.zst"));
    if !path.is_file() {
        let base = mir_url
            .context("baseline package is absent and mir-url is not configured")?
            .trim_end_matches('/');
        let url = format!("{base}/{hash}.rpkg.zst");
        let temporary = NamedTempFile::new_in(&folder)?;
        crate::http::get(&url, temporary.path())?;
        temporary
            .persist(&path)
            .map_err(|error| error.error)
            .with_context(|| format!("can't install {}", path.display()))?;
    }
    let packed = fs::read(&path).with_context(|| format!("can't read {}", path.display()))?;
    let mut decoder = zstd::Decoder::new(&packed[..]).context("baseline MIR is not zstd")?;
    let mut json = Vec::new();
    decoder
        .read_to_end(&mut json)
        .context("can't unpack baseline MIR")?;
    ensure!(
        snek::Digest::of(&json).to_string() == hash,
        "baseline package {hash} has the wrong SHA-256"
    );
    load_bytes(&json)
}

/// The same loader for an already available package object.
fn load_bytes(bytes: &[u8]) -> Result<Baseline> {
    let version = schema_version(bytes)?;
    if version == 1 {
        return Ok(Baseline::First(
            snek_semver::read_v1(bytes).map_err(|error| anyhow::anyhow!(error))?,
        ));
    }
    if version == 2 {
        return Ok(Baseline::Second(
            snek_semver::read_v2(bytes).map_err(|error| anyhow::anyhow!(error))?,
        ));
    }
    if version == 3 {
        return Ok(Baseline::Loaded(
            snek_semver::read_v3(bytes).map_err(anyhow::Error::msg)?,
        ));
    }
    if version < pkg::SCHEMA_VERSION {
        return Ok(Baseline::OlderSchema { version });
    }
    ensure!(
        version == pkg::SCHEMA_VERSION,
        "baseline MIR schema version {version} is newer than {}",
        pkg::SCHEMA_VERSION
    );
    Ok(Baseline::Loaded(
        Package::read(bytes).map_err(|error| anyhow::anyhow!(error))?,
    ))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn missing_schema_is_reported_as_older() {
        let result = load_bytes(br#"{"schema_version":0}"#).expect("version is readable");
        assert!(matches!(result, Baseline::OlderSchema { version: 0 }));
    }

    #[test]
    fn current_schema_requires_a_package() {
        let result =
            load_bytes(format!(r#"{{"schema_version":{}}}"#, pkg::SCHEMA_VERSION).as_bytes());
        assert!(result.is_err());
    }

    /// A release of before schema 2 is compared, and never passes as one that changed nothing.
    #[test]
    fn schema_1_is_read_by_its_own_reader() {
        let error = load_bytes(br#"{"schema_version":1}"#).expect_err("it has no program");
        assert!(!error.to_string().contains("only reads"), "{error}");
    }
}
