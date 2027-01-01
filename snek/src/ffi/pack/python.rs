//! Both stable CPython ABIs and the sdist use the same metadata and extension bytes.
use super::{Digest, Entries, Language, Libraries, Pack, archive, directory};
use anyhow::{Result, ensure};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use std::fmt::Write;

const PLATFORMS: [(&str, &str); 6] = [
    ("linux-x64", "manylinux_2_28_x86_64"),
    ("linux-arm64", "manylinux_2_28_aarch64"),
    ("mac-x64", "macosx_13_0_x86_64"),
    ("mac-arm64", "macosx_13_0_arm64"),
    ("windows-x64", "win_amd64"),
    ("windows-arm64", "win_arm64"),
];

/// Pure libraries use unversioned imports. An SDK link can bind newer
/// versions, e.g. pthread_create@GLIBC_2.34 even for a single worker.
pub(super) fn linux_tag(platform: &str, versions: &str) -> Result<String> {
    let mut required = 28;
    for name in versions
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Name: GLIBC_"))
    {
        let Some(minor) = name.strip_prefix("2.").and_then(|v| v.split('.').next()) else {
            anyhow::bail!("unsupported glibc requirement {name}");
        };
        required = required.max(minor.parse::<u32>()?);
    }
    Ok(platform.replace("manylinux_2_28_", &format!("manylinux_2_{required}_")))
}

/// A hyphen in the version introduces a build tag in a wheel filename (PEP 427).
pub(super) fn check_version(version: &str) -> Result<()> {
    ensure!(
        !version.contains('-'),
        "cannot use {version} as a Python wheel version. A hyphen separates fields in the filename"
    );
    Ok(())
}

impl Pack<'_> {
    pub(super) fn python(&self, libraries: &Libraries) -> Result<Vec<String>> {
        let name = self.name;
        let package = name.replace('-', "_");
        let version = &self.facts.version;
        let license = &self.facts.license;
        let repository = &self.facts.repository;
        let summary = format!("The functions of {name} for Python");
        let metadata = format!(
            "Metadata-Version: 2.4\nName: {name}\nVersion: {version}\nSummary: {summary}\n\
            License-Expression: {license}\nProject-URL: Repository, {repository}\nRequires-Python: >=3.11\n"
        );
        let bindings = directory(&self.bindings("python"), "")?;
        let root = format!("{package}-{version}");
        let mut source = Entries::new();
        for (file, bytes) in &bindings {
            source.insert(format!("{root}/{file}"), bytes.clone());
        }
        source.insert(format!("{root}/PKG-INFO"), metadata.as_bytes().to_vec());
        let pyproject = format!(
            r#"[build-system]
requires = ["setuptools>=77"]
build-backend = "setuptools.build_meta"

[project]
name = "{name}"
version = "{version}"
description = "{summary}"
license = {}
requires-python = ">=3.11"

[project.urls]
Repository = {}
"#,
            toml::Value::String(license.clone()),
            toml::Value::String(repository.clone())
        );
        source.insert(format!("{root}/pyproject.toml"), pyproject.into_bytes());
        let setup = include_str!("setup.py.in")
            .replace("@NAME@", &package)
            .replace("@VERSION@", version);
        source.insert(format!("{root}/setup.py"), setup.into_bytes());

        let mut artifacts = vec![];
        let mut targets = vec![];
        for (python, abi) in [("cp311", "abi3"), ("cp315", "abi3t")] {
            let native = libraries.get(&format!("python/{abi}"))?;
            for (target, platform) in PLATFORMS {
                let prefix = format!("{target}/");
                let mut files = native
                    .iter()
                    .filter(|(file, _)| file.starts_with(&prefix))
                    .peekable();
                if files.peek().is_none() {
                    continue;
                }
                let mut extensions = files.filter(|(file, _)| {
                    [".so", ".dylib", ".pyd"]
                        .iter()
                        .any(|ext| file.ends_with(ext))
                });
                let (Some((file, extension)), None) = (extensions.next(), extensions.next()) else {
                    anyhow::bail!("expected one Python extension for {abi}/{target}");
                };
                targets.push(target);
                source.insert(format!("{root}/lib/{abi}/{file}"), extension.clone());

                // Only driver builds have native-libs and versioned SDK imports.
                // Pure wheels still need just the standalone tool set.
                let platform = if target.starts_with("linux-")
                    && native.contains_key(&format!("{target}/native-libs"))
                {
                    let path = self.root.join("libraries/python").join(abi).join(file);
                    let info = super::run_tool(
                        mir2llvm::tools::command("llvm-readobj")
                            .arg("--version-info")
                            .arg(path),
                    )?;
                    linux_tag(platform, &info)?
                } else {
                    platform.to_owned()
                };
                let tag = format!("{python}-{abi}-{platform}");
                let mut wheel = bindings.clone();
                wheel.insert(format!("{package}/py.typed"), vec![]);
                let suffix = if target.starts_with("windows-") {
                    "pyd".to_owned()
                } else {
                    format!("{abi}.so")
                };
                wheel.insert(format!("{package}/_native.{suffix}"), extension.clone());
                let dist = format!("{package}-{version}.dist-info");
                wheel.insert(format!("{dist}/METADATA"), metadata.as_bytes().to_vec());
                let spec = format!(
                    "Wheel-Version: 1.0\nGenerator: snek-ffi\nRoot-Is-Purelib: false\nTag: {tag}\n"
                );
                wheel.insert(format!("{dist}/WHEEL"), spec.into_bytes());
                self.attest(
                    &mut wheel,
                    &format!("{dist}/snek-ffi.json"),
                    Language::Python,
                    [target],
                )?;
                let mut record = String::new();
                for (file, bytes) in &wheel {
                    let digest = URL_SAFE_NO_PAD.encode(Digest::of(bytes).as_bytes());
                    writeln!(record, "{file},sha256={digest},{}", bytes.len())?;
                }
                writeln!(record, "{dist}/RECORD,,")?;
                wheel.insert(format!("{dist}/RECORD"), record.into_bytes());
                let filename = format!("{package}-{version}-{tag}.whl");
                archive::zip(&self.root.join(&filename), &wheel)?;
                artifacts.push(filename);
            }
        }
        ensure!(!targets.is_empty(), "no Python target libraries");
        self.attest(
            &mut source,
            &format!("{root}/snek-ffi.json"),
            Language::Python,
            targets,
        )?;
        let file = format!("{package}-{version}.tar.gz");
        archive::tar(&self.root.join(&file), &source)?;
        artifacts.push(file);
        Ok(artifacts)
    }
}
