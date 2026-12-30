//! Every archive gets the same order, file mode and earliest representable time.
use anyhow::{Context, Result, ensure};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::Path;
use zip::{DateTime, ZipArchive, ZipWriter, write::SimpleFileOptions};

pub(super) type Entries = BTreeMap<String, Vec<u8>>;

pub(super) fn stamp(value: &impl Serialize) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub(super) fn directory(root: &Path, prefix: &str) -> Result<Entries> {
    let mut entries = Entries::new();
    for item in fs::read_dir(root).with_context(|| root.display().to_string())? {
        let item = item?;
        let name = item
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("non-UTF-8 filename in {}", root.display()))?;
        if name == ".git" || name.ends_with(".log") {
            continue;
        }
        let kind = item.file_type()?;
        if kind.is_dir() {
            entries.extend(directory(&item.path(), &format!("{prefix}{name}/"))?);
        } else {
            ensure!(kind.is_file(), "{} isn't a file", item.path().display());
            entries.insert(format!("{prefix}{name}"), fs::read(item.path())?);
        }
    }
    Ok(entries)
}

pub(super) fn tar(path: &Path, entries: &Entries) -> Result<()> {
    let gzip = GzEncoder::new(BufWriter::new(File::create(path)?), Compression::best());
    let mut tar = tar::Builder::new(gzip);
    for (name, data) in entries {
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_mtime(0);
        header.set_size(data.len().try_into()?);
        tar.append_data(&mut header, name, data.as_slice())?;
    }
    tar.into_inner()?.finish()?.flush()?;
    verify_tar(path)
}

pub(super) fn verify_tar(path: &Path) -> Result<()> {
    let gzip = GzDecoder::new(BufReader::new(File::open(path)?));
    ensure!(
        gzip.header().is_some_and(|header| header.mtime() == 0),
        "invalid gzip timestamp in {}",
        path.display()
    );
    let mut tar = tar::Archive::new(gzip);
    for entry in tar.entries()? {
        let entry = entry?;
        ensure!(
            entry.header().mtime()? == 0,
            "archive {} contains a timestamp in {}",
            path.display(),
            entry.path()?.display()
        );
    }
    Ok(())
}

pub(super) fn zip(path: &Path, entries: &Entries) -> Result<()> {
    let mut writer = ZipWriter::new(BufWriter::new(File::create(path)?));
    let options = SimpleFileOptions::default()
        .last_modified_time(DateTime::DEFAULT)
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);
    for (name, bytes) in entries {
        writer.start_file(name, options)?;
        writer.write_all(bytes)?;
    }
    writer.finish()?.flush()?;
    verify_zip(path)
}

pub(super) fn verify_zip(path: &Path) -> Result<()> {
    let mut archive = ZipArchive::new(BufReader::new(File::open(path)?))?;
    for index in 0..archive.len() {
        let file = archive.by_index(index)?;
        ensure!(
            file.last_modified() == Some(DateTime::DEFAULT),
            "archive {} contains a timestamp in {}",
            path.display(),
            file.name()?
        );
    }
    Ok(())
}
